//! In-app updates: check the signed GitHub Releases manifest, verify and
//! download the release archive, replace the installed copy and let the user
//! restart into it.
//!
//! `nsh-updater` owns the manifest signature check, archive verification and
//! the platform-specific replacement (macOS app bundle, Windows installed
//! directory, Linux directory). This module supplies the transport through
//! nsh's platform HTTP stack and keeps the small observable state the
//! Settings page and status bar render.

use std::path::PathBuf;
use std::sync::OnceLock;

use nsh_core::platform::{HttpCache, HttpRequest};
use nsh_core::prelude::*;
use nsh_updater::{Available, Config, Download, install::Installation};

/// The updater configuration written into the package's `nsh/assets/` and
/// embedded in the binary. Both must be byte-for-byte identical for
/// `Installation::current` to recognise an installed copy.
pub(crate) const CONFIG_BYTES: &[u8] = include_bytes!("../../assets/updater.json");

/// The version this binary was built as.
pub(crate) const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the update flow is doing now. Only state changes in this enum are
/// rare (a check, a download, a restart), so the Settings page can rebuild
/// on it without touching scan progress.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum UpdatePhase {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available {
        version: String,
    },
    Downloading {
        version: String,
    },
    Installing {
        version: String,
    },
    Ready {
        version: String,
    },
    Error(String),
}

/// The shared update state signal, kept apart from [`crate::ui::state::AppState`]
/// so an update check never rebuilds the scan workspace.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct UpdateState {
    pub(crate) phase: UpdatePhase,
    pub(crate) available: Option<Available>,
    pub(crate) installable: bool,
}

pub(crate) fn state() -> Signal<UpdateState> {
    global::<UpdateState>()
}

fn config() -> Result<&'static Config, String> {
    static CONFIG: OnceLock<Result<Config, String>> = OnceLock::new();
    CONFIG
        .get_or_init(|| Config::parse(CONFIG_BYTES).map_err(|e| e.to_string()))
        .as_ref()
        .map_err(Clone::clone)
}

fn installation() -> Option<Installation> {
    let config = config().ok()?;
    Installation::current(&config.id, CONFIG_BYTES)
}

/// Whether this process is a packaged install that the updater can recognise.
/// Development `cargo run` builds have no `nsh/` resources next to them.
pub(crate) fn is_packaged() -> bool {
    installation().is_some()
}

/// Check for an update silently when the app starts if it is a packaged copy.
pub(crate) fn auto_check() {
    if is_packaged() {
        check(false);
    }
}

/// Check GitHub Releases for a newer signed manifest.
///
/// `manual` reports "up to date" and errors in a toast; the background check
/// leaves errors in place silently so a missing network never nags at launch.
pub(crate) fn check(manual: bool) {
    if matches!(
        state().with_untracked(|s| s.phase.clone()),
        UpdatePhase::Checking | UpdatePhase::Downloading { .. } | UpdatePhase::Installing { .. }
    ) {
        return;
    }
    state().update(|s| {
        s.phase = UpdatePhase::Checking;
        s.available = None;
        s.installable = false;
    });
    crate::ui::actions::app_spawn(async move {
        match fetch_available().await {
            Ok(Some(available)) => {
                let version = available.version.clone();
                let installable = installation().is_some_and(|inst| inst.can_install());
                state().update(|s| {
                    s.available = Some(available);
                    s.installable = installable;
                    s.phase = UpdatePhase::Available {
                        version: version.clone(),
                    };
                });
                crate::ui::toast::notify(
                    format!("dedupe {version} is available — open Settings to install it."),
                    false,
                );
            }
            Ok(None) => {
                state().update(|s| s.phase = UpdatePhase::UpToDate);
                if manual {
                    crate::ui::toast::notify("dedupe is up to date.".to_owned(), false);
                }
            }
            Err(message) => {
                if manual {
                    state().update(|s| s.phase = UpdatePhase::Error(message.clone()));
                    crate::ui::toast::notify(message, true);
                } else {
                    state().update(|s| s.phase = UpdatePhase::Idle);
                }
            }
        }
    });
}

async fn fetch_available() -> Result<Option<Available>, String> {
    let config = config()?;
    let manifest = fetch_bytes(&config.manifest_url()).await?;
    let signature = match config.signature_url() {
        Some(url) => Some(fetch_bytes(&url).await?),
        None => None,
    };
    config
        .check(&manifest, signature.as_deref(), &nsh_updater::platform())
        .map_err(|e| e.to_string())
}

async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let request = HttpRequest::get(url).cache(HttpCache::NoStore);
    let response = fetch(request)
        .await
        .map_err(|e| format!("Could not reach the update server: {e}"))?;
    if !response.ok() {
        return Err(format!(
            "The update server returned HTTP {}.",
            response.status()
        ));
    }
    Ok(response.body)
}

/// Download, verify and install the available update. The installed copy is
/// replaced in place; the app stays running until [`restart`] is pressed.
pub(crate) fn install() {
    if matches!(
        state().with_untracked(|s| s.phase.clone()),
        UpdatePhase::Checking
            | UpdatePhase::Downloading { .. }
            | UpdatePhase::Installing { .. }
            | UpdatePhase::Ready { .. }
    ) {
        return;
    }
    let Some(available) = state().with_untracked(|s| s.available.clone()) else {
        return;
    };
    if !state().with_untracked(|s| s.installable) {
        open_download_page();
        return;
    }
    let version = available.version.clone();
    state().update(|s| {
        s.phase = UpdatePhase::Downloading {
            version: version.clone(),
        };
    });
    crate::ui::actions::app_spawn(async move {
        let result = download_and_install(available, &version).await;
        match result {
            Ok(()) => {
                state().update(|s| {
                    s.phase = UpdatePhase::Ready {
                        version: version.clone(),
                    };
                });
                crate::ui::toast::notify(
                    format!("dedupe {version} is ready. Restart to finish updating."),
                    false,
                );
            }
            Err(message) => {
                state().update(|s| s.phase = UpdatePhase::Error(message.clone()));
                crate::ui::toast::notify(message, true);
            }
        }
    });
}

async fn download_and_install(available: Available, version: &str) -> Result<(), String> {
    let config = config()?;
    let sha256 = available
        .sha256
        .clone()
        .ok_or_else(|| "This platform has no downloadable update archive.".to_owned())?;
    let bytes = fetch_bytes(&available.url).await?;
    let mut download = Download::new(&sha256, available.size);
    download.update(&bytes).map_err(|e| e.to_string())?;
    download.finish().map_err(|e| e.to_string())?;

    state().update(|s| {
        s.phase = UpdatePhase::Installing {
            version: version.to_owned(),
        };
    });

    let tmp = temp_archive_path(version);
    let tmp_for_install = tmp.clone();
    let installed = blocking(move || -> Result<(), String> {
        std::fs::write(&tmp_for_install, &bytes)
            .map_err(|e| format!("Could not save the downloaded update: {e}"))?;
        let result = (|| -> Result<(), String> {
            let installation = Installation::current(&config.id, CONFIG_BYTES).ok_or_else(|| {
                "This copy of dedupe was not installed by its package, so it cannot update itself."
                    .to_owned()
            })?;
            if !installation.can_install() {
                return Err(
                    "This copy of dedupe is installed read-only. Open the release page to download \
                     the new version."
                        .to_owned(),
                );
            }
            installation.remove_leftovers();
            installation
                .install(&tmp_for_install)
                .map(|_| ())
                .map_err(|e| format!("Could not install the update: {e}"))
        })();
        let _ = std::fs::remove_file(&tmp_for_install);
        result
    })
    .await;
    match installed {
        Ok(result) => result,
        Err(e) => Err(format!("The update task failed: {e}")),
    }
}

fn temp_archive_path(version: &str) -> PathBuf {
    let clean: String = version
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    std::env::temp_dir().join(format!(
        "dedupe-update-{}-{clean}.archive",
        std::process::id()
    ))
}

/// Open the GitHub release page for the offered update, for copies that
/// cannot be replaced in place (such as a system package install).
pub(crate) fn open_download_page() {
    let version = state().with_untracked(|s| {
        s.available
            .as_ref()
            .map(|a| a.version.clone())
            .filter(|v| !v.is_empty())
    });
    let url = match version {
        Some(version) => format!("https://github.com/naterminch/dedupe/releases/tag/v{version}"),
        None => "https://github.com/naterminch/dedupe/releases/latest".to_owned(),
    };
    drop(open_url(url));
}

/// Restart into the newly installed copy.
pub(crate) fn restart() {
    nsh_core::element::desktop::restart();
}

/// The heading and hint shown in Settings for the current update state.
pub(crate) fn status_line(phase: &UpdatePhase, installable: bool) -> (String, bool) {
    match phase {
        UpdatePhase::Idle => (
            format!(
                "Current version v{CURRENT_VERSION}. Updates are checked from GitHub Releases."
            ),
            false,
        ),
        UpdatePhase::Checking => (
            "Checking GitHub Releases for a newer version…".to_owned(),
            false,
        ),
        UpdatePhase::UpToDate => (
            format!("You're on the latest version (v{CURRENT_VERSION})."),
            false,
        ),
        UpdatePhase::Available { version } => (
            if installable {
                format!(
                    "dedupe {version} is available. Download it and restart to finish updating."
                )
            } else {
                format!(
                    "dedupe {version} is available. This copy was installed by your package \
                     manager; open the release page to download it."
                )
            },
            false,
        ),
        UpdatePhase::Downloading { version } => (format!("Downloading dedupe {version}…"), false),
        UpdatePhase::Installing { version } => (format!("Installing dedupe {version}…"), false),
        UpdatePhase::Ready { version } => (
            format!("dedupe {version} is ready. Restart to finish updating."),
            false,
        ),
        UpdatePhase::Error(message) => (message.clone(), true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_update_config_matches_this_build() {
        let config = config().expect("assets/updater.json is valid");
        assert_eq!(config.id, crate::ui::app::APP_ID);
        assert_eq!(config.version, CURRENT_VERSION);
        assert!(config.github.is_some());
        assert!(config.public_key.is_some(), "manifests must be signed");
    }

    #[test]
    fn status_lines_cover_every_update_state() {
        let (hint, error) = status_line(
            &UpdatePhase::Available {
                version: "1.2.3".to_owned(),
            },
            true,
        );
        assert!(hint.contains("1.2.3") && hint.contains("restart"));
        assert!(!error);
        let (hint, error) = status_line(
            &UpdatePhase::Available {
                version: "1.2.3".to_owned(),
            },
            false,
        );
        assert!(hint.contains("package manager"));
        assert!(!error);
        let (hint, error) = status_line(&UpdatePhase::Error("offline".to_owned()), false);
        assert_eq!(hint, "offline");
        assert!(error);
    }
}
