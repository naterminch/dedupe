//! Headless tests of the desktop shell: the real app on an nsh engine
//! without a window, plus the state transitions behind its controls.
//!
//! The engine tests drive the production [`DedupeApp`] root through the
//! steps a user takes (press, type, submit) and assert on what the screen
//! shows. Prefs and the clean-up history are pointed at temp files under
//! [`ENV_LOCK`] (the env vars are process-global), so nothing here touches
//! the real `~/.dedupe/dedupe.json` or `~/.dedupe/history.json`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, MutexGuard, PoisonError};

use nsh_core::Size;
use nsh_core::element::Root;
use nsh_core::prelude::px;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

use crate::actions::Disposition;
use crate::matching::{Group, GroupMember, KeepReason};
use crate::media::MediaKind;
use crate::prefs::ENV_LOCK;
use crate::ui::actions;
use crate::ui::root::DedupeApp;
use crate::ui::state::{AppState, Cleared, FolderEntry, Went};

/// One headless engine on temp prefs and history files, holding [`ENV_LOCK`]
/// for the whole test (bootstrap loads both on mount).
fn start() -> (Headless, PrefsGuard) {
    start_with(|| {})
}

/// [`start`], running `prepare` once the temp files are in place and before
/// the app mounts and reads them.
fn start_with(prepare: impl FnOnce()) -> (Headless, PrefsGuard) {
    start_with_network(prepare, None)
}

fn start_with_network(
    prepare: impl FnOnce(),
    network: Option<Arc<dyn nsh_engine::Network>>,
) -> (Headless, PrefsGuard) {
    let lock = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let path = std::env::temp_dir().join(format!(
        "dedupe-ui-prefs-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    // SAFETY: ENV_LOCK is held for the whole test, so no other test thread
    // reads or writes the environment meanwhile.
    unsafe { std::env::set_var("DEDUPE_PREFS", &path) };
    // SAFETY: as above.
    unsafe { std::env::set_var("DEDUPE_HISTORY", path.with_extension("history.json")) };
    prepare();
    let config = EngineConfig {
        viewport: Size::new(px(1120.0), px(640.0)),
        network,
        ..EngineConfig::new(Root::of::<DedupeApp>())
    };
    let app = Headless::start(config).expect("the engine starts");
    (app, PrefsGuard { _lock: lock, path })
}

struct PrefsGuard {
    _lock: MutexGuard<'static, ()>,
    path: PathBuf,
}

impl Drop for PrefsGuard {
    fn drop(&mut self) {
        // SAFETY: `_lock` drops after this, so the lock is still held.
        unsafe { std::env::remove_var("DEDUPE_PREFS") };
        // SAFETY: as above.
        unsafe { std::env::remove_var("DEDUPE_HISTORY") };
        let _ = std::fs::remove_file(self.path.with_extension("history.json"));
        let _ = std::fs::remove_file(&self.path);
    }
}

fn member(path: &str, size: u64, keep: bool, similarity: Option<f64>) -> GroupMember {
    GroupMember {
        path: PathBuf::from(path),
        size,
        mtime_secs: None,
        keep,
        reference: false,
        media: None,
        similarity,
        content_hash: None,
        fingerprint_res: None,
    }
}

fn group(index: usize, members: Vec<GroupMember>) -> Group {
    Group {
        index,
        hash: format!("test-hash-{index}"),
        media_kind: MediaKind::Other,
        similarity: None,
        keep_reason: KeepReason::FirstAlphabetically,
        members,
    }
}

#[test]
fn shell_shows_the_core_controls() {
    let (mut app, _guard) = start();
    app.wait_for("text:dedupe").expect("header title");
    app.wait_for("text:Scan for duplicates")
        .expect("scan button");
    assert!(
        app.screen().count("label:Settings").unwrap_or(0) > 0,
        "settings button"
    );
    assert!(app.shows("Folders"), "sidebar heading");
}

/// The window edge is not a scroll: every view the layout places has to end
/// inside the client, or the bottom of the app is unreachable. This pins the
/// 1120x640 viewport the rest of the suite lays out against. The ambient
/// backdrop layer is the one exception: decorative, full-window, and never
/// interactive.
#[test]
fn no_view_extends_past_the_window() {
    let (mut app, _guard) = start();
    app.wait_for("text:dedupe").expect("header");
    let nodes = app.screen().layout_nodes();
    let backdrop: Vec<_> = nodes
        .iter()
        .filter(|n| n.test_id.as_deref() == Some(crate::ui::widgets::BACKDROP_TEST_ID))
        .map(|n| n.id)
        .collect();
    assert!(
        !backdrop.is_empty(),
        "the ground carries its backdrop layer"
    );
    let in_backdrop = |mut id| {
        while let Some(node) = nodes.iter().find(|n| n.id == id) {
            if backdrop.contains(&node.id) {
                return true;
            }
            if node.parent == id {
                break;
            }
            id = node.parent;
        }
        false
    };
    let overflow: Vec<String> = nodes
        .iter()
        .filter(|node| node.bounds.origin.y.0 + node.bounds.size.height.0 > 640.5)
        .filter(|node| !in_backdrop(node.id))
        .map(|node| {
            format!(
                "{:?} at y={:.1} h={:.1}",
                node.kind, node.bounds.origin.y.0, node.bounds.size.height.0
            )
        })
        .collect();
    assert!(
        overflow.is_empty(),
        "views placed past the window bottom: {overflow:#?}"
    );
}

#[test]
fn settings_page_opens_and_closes() {
    let (mut app, _guard) = start();
    app.wait_for("label:Settings").expect("settings button");
    app.press("label:Settings").expect("open settings");
    app.wait_for("text:Preferences").expect("settings nav");
    app.press("label:Scan workspace").expect("close settings");
    app.wait_for("text:Scan for duplicates")
        .expect("main flow returns");
}

#[test]
fn scan_status_strip_belongs_to_the_workspace() {
    let (mut app, _guard) = start();
    app.wait_for("text:Choose a folder and press Scan.")
        .expect("status strip on the workspace");
    app.press("label:Settings").expect("open settings");
    app.wait_for("text:Preferences").expect("settings nav");
    app.wait_for_gone(
        "text:Choose a folder and press Scan.",
        std::time::Duration::from_secs(1),
    )
    .expect("settings owns its whole page");
    app.press("label:History").expect("open history");
    app.wait_for("text:History").expect("history heading");
    assert!(
        !app.shows("Choose a folder and press Scan."),
        "history owns its whole page"
    );
    app.press("label:Scan workspace")
        .expect("back to workspace");
    app.wait_for("text:Choose a folder and press Scan.")
        .expect("status strip returns with the workspace");
}

#[test]
fn settings_shows_the_updates_section() {
    let (mut app, _guard) = start();
    app.wait_for("label:Settings").expect("settings button");
    app.press("label:Settings").expect("open settings");
    app.wait_for("text:Application updates")
        .expect("updates row");
    app.wait_for("text:Check for updates")
        .expect("update check button");
}

#[test]
fn update_check_surfaces_network_errors() {
    let mut response = nsh_testing::StubResponse::default();
    response.status = 500;
    let network = Arc::new(nsh_testing::StubNetwork::new([(
        "GET https://github.com/naterminch/dedupe/releases/latest/download/latest.json".to_owned(),
        response,
    )]));
    let (mut app, _guard) = start_with_network(|| {}, Some(network));
    app.wait_for("label:Settings").expect("settings button");
    app.press("label:Settings").expect("open settings");
    app.wait_for("text:Check for updates")
        .expect("update check button");
    app.press("text:Check for updates")
        .expect("press check for updates");
    app.wait_for("text:The update server returned HTTP 500.")
        .expect("the failed check is reported in Settings");
}

#[test]
fn scan_without_folders_explains_what_is_missing() {
    let (mut app, _guard) = start();
    app.wait_for("text:Scan for duplicates")
        .expect("scan button");
    app.press("text:Scan for duplicates").expect("press scan");
    app.wait_for("text:/Add a folder/")
        .expect("status names the missing folder");
}

#[test]
fn adding_a_folder_updates_the_sidebar() {
    let (mut app, _guard) = start();
    app.wait_for("text:Scan a folder").expect("folder input");
    // Paste is one edit (a single change event): typing a path one key at a
    // time loses the keys after the first, because the placeholder's
    // removal shifts the node ids the harness cached for the input.
    let mut pasted = nsh_core::PasteEvent::default();
    pasted.text = r"C:\media".to_owned();
    app.paste("text:Scan a folder", &pasted)
        .expect("paste the path");
    app.press("label:Add folder").expect("press add");
    app.wait_for(r"text:C:\media").expect("folder row appears");
    app.wait_for("label:Remove folder").expect("row controls");
}

/// Reset puts every persisted setting back to its shipped default.
#[test]
fn resetting_settings_restores_the_defaults() {
    let mut s = AppState {
        types_input: "png".to_string(),
        min_size_input: "10MB".to_string(),
        exact: true,
        no_cache: true,
        trash: false,
        remember_folders: false,
        wheel_page: true,
        sort_biggest: true,
        find_index: Some(3),
        match_index: Some(2),
        image_hash_index: Some(4),
        hash_index: Some(2),
        keep_index: Some(3),
        partial_clips: true,
        music_by_content: true,
        ..AppState::default()
    };
    s.apply_prefs(&crate::prefs::GuiPrefs::default());
    assert_eq!(s.types_input, "");
    assert_eq!(s.min_size_input, crate::ui_helpers::NO_LIMIT_LABEL);
    assert!(s.trash, "trash is the default");
    assert!(s.remember_folders, "remembering folders is the default");
    assert!(!s.wheel_page, "a notch scrolls a fixed step by default");
    assert_eq!(s.find_index, Some(0));
    assert_eq!(s.match_index, Some(0));
    assert_eq!(s.image_hash_index, Some(0));
    assert_eq!(s.hash_index, Some(0));
    assert_eq!(s.keep_index, Some(0));
    assert!(!s.exact);
    assert!(!s.no_cache);
    assert!(!s.partial_clips);
    assert!(!s.music_by_content);
    assert!(!s.sort_biggest);
}

/// A settings reset is not a session reset: the live folder list survives.
#[test]
fn resetting_settings_keeps_the_live_folder_list() {
    let mut s = AppState {
        folders: vec![FolderEntry {
            path: r"C:\media".to_string(),
            reference: true,
        }],
        ..AppState::default()
    };
    s.apply_prefs(&crate::prefs::GuiPrefs::default());
    assert_eq!(s.folders.len(), 1);
    assert!(s.folders[0].reference);
}

/// Posters and playback are ffmpeg's job; ffprobe only adds metadata. A
/// missing ffprobe must not be reported as "no previews".
#[test]
fn the_media_chip_reports_previews_on_ffmpeg_alone() {
    use crate::ui::results::media_status_text;
    assert_eq!(media_status_text(true, true, true).0, "Video previews on");
    assert_eq!(media_status_text(true, true, false).0, "Video previews on");
    assert_eq!(media_status_text(true, false, true).0, "No video previews");
    assert_eq!(
        media_status_text(false, false, false).0,
        "Checking video support…"
    );
    assert!(
        media_status_text(true, true, false).1.contains("ffprobe"),
        "the ffmpeg-only tooltip should name the missing tool"
    );
}

/// Ticking everything is a delete intent, so the copies a delete would never
/// take stay unticked.
#[test]
fn select_all_duplicates_skips_keepers_and_locked_copies() {
    let mut locked = member("c", 10, false, None);
    locked.reference = true;
    let mut s = AppState {
        groups: vec![group(
            1,
            vec![
                member("a", 10, true, None),
                member("b", 10, false, None),
                locked,
            ],
        )],
        ..AppState::default()
    };
    actions::reselect_all_dups(&mut s);
    assert_eq!(s.selected.len(), 1);
    assert!(s.selected.contains(&PathBuf::from("b")));
    assert!(!s.selected.contains(&PathBuf::from("a")));
    assert!(!s.selected.contains(&PathBuf::from("c")));
}

#[test]
fn recount_counts_duplicates_and_reclaimable_bytes() {
    let mut s = AppState {
        groups: vec![
            group(
                1,
                vec![member("a", 100, true, None), member("b", 100, false, None)],
            ),
            group(
                2,
                vec![
                    member("c", 50, true, None),
                    member("d", 50, false, None),
                    member("e", 50, false, None),
                ],
            ),
        ],
        ..AppState::default()
    };
    actions::recount(&mut s);
    assert_eq!(s.dup_files, 3);
    assert_eq!(s.reclaim_bytes, 200);
}

#[test]
fn similarity_floor_drops_members_below_it() {
    let members = vec![
        member("keep.jpg", 300, true, None),
        member("close.jpg", 200, false, Some(0.985)),
        member("far.jpg", 100, false, Some(0.95)),
    ];
    let mut s = AppState {
        scan_similarity: 0.95,
        groups: vec![group(1, members.clone())],
        base_groups: vec![group(1, members)],
        ..AppState::default()
    };
    actions::apply_threshold(&mut s, 0.98);
    assert!((s.min_sim - 0.98).abs() < 1e-9);
    assert_eq!(s.groups[0].members.len(), 2);
    assert!(
        s.groups[0]
            .members
            .iter()
            .all(|m| !m.path.ends_with("far.jpg"))
    );
}

#[test]
fn biggest_first_ordering_puts_the_most_reclaimable_group_first() {
    let base = vec![
        group(
            1,
            vec![member("a", 10, true, None), member("b", 10, false, None)],
        ),
        group(
            2,
            vec![member("c", 90, true, None), member("d", 90, false, None)],
        ),
    ];
    let mut s = AppState {
        groups: base.clone(),
        base_groups: base,
        sort_biggest: true,
        ..AppState::default()
    };
    actions::sort_groups(&mut s);
    assert_eq!(s.groups[0].index, 2);
}

#[test]
fn pending_targets_are_selected_duplicates_only() {
    let s = AppState {
        groups: vec![group(
            1,
            vec![
                member("keep", 10, true, None),
                member("dup", 10, false, None),
            ],
        )],
        selected: [PathBuf::from("keep"), PathBuf::from("dup")]
            .into_iter()
            .collect(),
        ..AppState::default()
    };
    let targets = actions::pending_targets(&s);
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].path, PathBuf::from("dup"));
}

/// Two copies of one group can sit in the same locked folder. Only one of
/// them can be the keeper, and a tick on the other must still delete nothing.
#[test]
fn pending_targets_skip_locked_copies() {
    let mut locked = member("backup/dup", 10, false, None);
    locked.reference = true;
    let s = AppState {
        groups: vec![group(
            1,
            vec![
                member("keep", 10, true, None),
                member("dup", 10, false, None),
                locked,
            ],
        )],
        selected: [PathBuf::from("dup"), PathBuf::from("backup/dup")]
            .into_iter()
            .collect(),
        ..AppState::default()
    };
    let targets = actions::pending_targets(&s);
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].path, PathBuf::from("dup"));
}

/// A keeper pick is a per-group decision: it moves the highlight, keeps the
/// member order, and leaves the other groups' ticks alone.
#[test]
fn keeper_picks_move_only_the_highlight() {
    let mut s = AppState {
        groups: vec![
            group(
                1,
                vec![
                    member("a", 10, true, None),
                    member("b", 10, false, None),
                    member("c", 10, false, None),
                ],
            ),
            group(
                2,
                vec![member("d", 10, true, None), member("e", 10, false, None)],
            ),
        ],
        selected: [PathBuf::from("b"), PathBuf::from("e")]
            .into_iter()
            .collect(),
        ..AppState::default()
    };
    // The pristine copy the similarity floor re-derives the list from.
    s.base_groups = s.groups.clone();
    let order: Vec<PathBuf> = s.groups[0].members.iter().map(|m| m.path.clone()).collect();
    actions::set_keeper_in(&mut s, 1, Path::new("c"));
    let after: Vec<PathBuf> = s.groups[0].members.iter().map(|m| m.path.clone()).collect();
    assert_eq!(order, after, "members keep their order");
    assert!(
        s.groups[0]
            .members
            .iter()
            .any(|m| m.path == Path::new("c") && m.keep),
        "the picked file becomes the keeper"
    );
    assert!(
        s.groups[0]
            .members
            .iter()
            .all(|m| m.path == Path::new("c") || !m.keep),
        "only one keeper per group"
    );
    // The retiring keeper becomes a ticked duplicate, exactly like every
    // other one in its group — the swap is visible (the tile turns amber,
    // the figure rises) and one untick takes it back off the list. The other
    // group is untouched, so a pick never re-ticks the whole list.
    assert!(s.selected.contains(Path::new("a")));
    assert!(s.selected.contains(Path::new("b")));
    assert!(!s.selected.contains(Path::new("c")));
    assert!(s.selected.contains(Path::new("e")));
    // The group now says the user chose its keeper — in the live list and
    // in the copy a floor change rebuilds it from — and the other group
    // keeps the scan's reason.
    assert_eq!(s.groups[0].keep_reason, KeepReason::ChosenByYou);
    assert_eq!(s.base_groups[0].keep_reason, KeepReason::ChosenByYou);
    assert_eq!(s.groups[1].keep_reason, KeepReason::FirstAlphabetically);
}

/// The confirmation lists every marked copy of every group — it is the last
/// look before files go, so it caps nothing away.
#[test]
fn confirm_plan_lists_every_marked_copy() {
    let mut members = vec![member("keep.txt", 10, true, None)];
    for i in 0..8 {
        members.push(member(&format!("dup-{i}.txt"), 10, false, None));
    }
    let s = AppState {
        groups: vec![group(1, members.clone())],
        selected: members
            .iter()
            .filter(|m| !m.keep)
            .map(|m| m.path.clone())
            .collect(),
        ..AppState::default()
    };
    let groups = actions::confirm_groups(&s);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].index, 1);
    assert_eq!(groups[0].keeper, "keep.txt");
    assert_eq!(groups[0].rows.len(), 8);
    assert_eq!(groups[0].bytes, 80);
}

/// The Delete button asks first: the confirmation names the keeper and the
/// file that would go, and Cancel leaves every file in place.
#[test]
fn delete_asks_for_confirmation_before_removing_anything() {
    let (mut app, _guard) = start();
    let dir = std::env::temp_dir().join(format!(
        "dedupe-confirm-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    for name in ["one.txt", "two.txt"] {
        std::fs::write(dir.join(name), vec![b'x'; 4096]).expect("fixture file");
    }
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within("text:/group/", std::time::Duration::from_secs(60))?;
        // Both copies are 4096 bytes, so the button names its exact count.
        app.wait_for("text:Delete 1 (4.10 KB)")?;
        app.press("text:Delete 1 (4.10 KB)")?;
        // Trash is the default delete: the confirmation names the move and
        // the way back.
        app.wait_for("text:Move 1 file to the trash?")?;
        app.wait_for(r"text:/Keeping (one|two)\.txt/")?;
        app.press("text:Cancel")?;
        // Cancel dismisses it without touching the files.
        let mut closed = false;
        for _ in 0..40 {
            if !app.shows("Move 1 file to the trash?") {
                closed = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        if !closed {
            return Err("Cancel did not dismiss the confirmation".to_string());
        }
        if !(dir.join("one.txt").is_file() && dir.join("two.txt").is_file()) {
            return Err("nothing may be removed before the delete is confirmed".to_string());
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("the delete confirmation asks first and cancels cleanly");
}

#[test]
fn scanning_without_folders_is_refused_with_a_helpful_message() {
    let s = AppState::default();
    let err = actions::collect_options(&s).expect_err("no folders to scan");
    assert!(err.contains("Add a folder"), "unexpected message: {err}");
}

#[test]
fn scan_reports_the_duplicate_groups_it_found() {
    let (mut app, _guard) = start();
    // A real folder with one duplicate pair and one unrelated file: the
    // pipeline runs for keeps (walk, hash, group), so this exercises the
    // async scan path end to end, not just state.
    let dir = std::env::temp_dir().join(format!(
        "dedupe-scan-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    for name in ["one.txt", "two.txt"] {
        std::fs::write(dir.join(name), vec![b'x'; 4096]).expect("fixture file");
    }
    std::fs::write(dir.join("unique.txt"), b"different bytes entirely").expect("unique file");
    // Paste is one edit (same reason as the folder-add test above).
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        // The scan pumps on the wall clock (200 ms timer loop), so poll the
        // rendered summary for up to a minute of real time.
        app.wait_for_within("text:/group/", std::time::Duration::from_secs(60))
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("scan produces the duplicate summary");
}

/// The keeper's tile says why it stays: a scan of `notes.txt` and its
/// `notes (1).txt` twin keeps the original, as "the others look like
/// copies", and picking the other copy by hand turns the reason into
/// "chosen by you".
#[test]
fn keeper_tile_shows_why_it_stays() {
    let (mut app, _guard) = start();
    let dir = std::env::temp_dir().join(format!(
        "dedupe-reason-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    for name in ["notes.txt", "notes (1).txt"] {
        std::fs::write(dir.join(name), vec![b'x'; 4096]).expect("fixture file");
    }
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within(
            "text:the others look like copies",
            std::time::Duration::from_secs(60),
        )?;
        app.press("text:Keep this one instead")?;
        app.wait_for("text:chosen by you")
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("the keeper's reason shows, and follows a manual pick");
}

/// The delete control is a checkbox whose word and state agree: it reads
/// "Delete", is unticked while the copy stays, and names the file so a
/// screen reader can tell one copy's checkbox from another's.
#[test]
fn duplicate_tick_is_a_named_delete_checkbox() {
    let (mut app, _guard) = start();
    let dir = std::env::temp_dir().join(format!(
        "dedupe-tick-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    for name in ["notes.txt", "notes (1).txt"] {
        std::fs::write(dir.join(name), vec![b'x'; 4096]).expect("fixture file");
    }
    let result: Result<(), String> = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within(
            "label:Delete notes (1).txt",
            std::time::Duration::from_secs(60),
        )?;
        app.wait_for("text:Delete")?;
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("the duplicate tick is a named delete checkbox");
}

/// A scan that finds media must render its groups: every member row draws a
/// thumbnail (photo from the file itself, video from a poster frame), and a
/// video whose poster cannot be extracted must not keep the list from
/// rendering.
#[test]
fn scan_renders_media_groups_and_their_thumbnails() {
    let (mut app, _guard) = start();
    let dir = std::env::temp_dir().join(format!(
        "dedupe-media-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    let photo = dir.join("one.png");
    image::RgbImage::from_pixel(8, 8, image::Rgb([200, 30, 40]))
        .save(&photo)
        .expect("write fixture png");
    std::fs::copy(&photo, dir.join("two.png")).expect("copy fixture png");
    // Videos with identical bytes that no decoder accepts: the worst case
    // for the preview path (poster extraction fails).
    std::fs::write(dir.join("one.mp4"), vec![7u8; 4096]).expect("fixture video");
    std::fs::copy(dir.join("one.mp4"), dir.join("two.mp4")).expect("copy fixture video");
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within("text:/group/", std::time::Duration::from_secs(60))?;
        // The member rows themselves, not just the summary chip.
        app.wait_for("text:/one\\.png/")
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("media groups render with their rows");
}

/// Every duplicate group starts expanded: after a scan both groups' members
/// are on screen without pressing Expand first.
#[test]
fn every_group_starts_expanded() {
    let (mut app, _guard) = start();
    let dir = std::env::temp_dir().join(format!(
        "dedupe-expanded-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    for (name, byte) in [
        ("a1.txt", b'a'),
        ("a2.txt", b'a'),
        ("b1.txt", b'b'),
        ("b2.txt", b'b'),
    ] {
        std::fs::write(dir.join(name), vec![byte; 4096]).expect("fixture file");
    }
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within("text:/2 groups/", std::time::Duration::from_secs(60))?;
        // Both groups' rows render with no Expand press in between.
        app.wait_for("text:/a1\\.txt/")?;
        app.wait_for("text:/b1\\.txt/")
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("every group renders expanded after a scan");
}

/// A video preview plays in place and stops again: the card swaps in the
/// muted player and the Stop pill puts it back, without leaving the list.
#[test]
fn video_preview_plays_and_stops() {
    let (mut app, _guard) = start();
    let dir = std::env::temp_dir().join(format!(
        "dedupe-video-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    std::fs::write(dir.join("one.mp4"), vec![7u8; 4096]).expect("fixture video");
    std::fs::copy(dir.join("one.mp4"), dir.join("two.mp4")).expect("copy fixture video");
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within("text:/group/", std::time::Duration::from_secs(60))?;
        // A video group offers the inline player: both cards have one, and
        // pressing either starts that card's clip.
        app.wait_for("label:Play video two.mp4")?;
        app.press("label:Play video two.mp4")?;
        app.wait_for("label:Stop video two.mp4")?;
        app.press("label:Stop video two.mp4")?;
        // Stopping returns the card to its poster/placeholder state.
        for _ in 0..60 {
            if app.screen().count("label:Stop video two.mp4").unwrap_or(0) == 0 {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Err("Stop left the preview playing".to_string())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("video previews play and stop in place");
}

/// Photos carry no player: the Play/Stop control and the play glyph belong to
/// videos, so an image card never offers an action with nothing behind it.
#[test]
fn image_cards_have_no_play_button() {
    let (mut app, _guard) = start();
    let dir = std::env::temp_dir().join(format!(
        "dedupe-image-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    std::fs::write(dir.join("one.png"), vec![1u8; 4096]).expect("fixture image");
    std::fs::copy(dir.join("one.png"), dir.join("two.png")).expect("copy fixture image");
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within("text:/group/", std::time::Duration::from_secs(60))?;
        app.wait_for("text:/one\\.png/")?;
        // Let a wrongly offered control show up before asserting it is absent.
        std::thread::sleep(std::time::Duration::from_millis(300));
        let players = app.screen().count("label:Play video one.png").unwrap_or(0)
            + app.screen().count("label:Play video two.png").unwrap_or(0)
            + app.screen().count("label:Stop video one.png").unwrap_or(0)
            + app.screen().count("label:Stop video two.png").unwrap_or(0);
        if players > 0 {
            return Err("an image card offers a play control".to_string());
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("image cards render without play controls");
}

/// Grid is the original layout, List is the opt-in compact one: switching
/// re-lays the same results and keeps the group open and its members listed.
#[test]
fn layout_switch_keeps_the_results_listed() {
    let (mut app, _guard) = start();
    let dir = std::env::temp_dir().join(format!(
        "dedupe-layout-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    std::fs::write(dir.join("one.png"), vec![2u8; 4096]).expect("fixture image");
    std::fs::copy(dir.join("one.png"), dir.join("two.png")).expect("copy fixture image");
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within("text:/group/", std::time::Duration::from_secs(60))?;
        app.wait_for("text:/one\\.png/")?;
        // List, then back to Grid: the same two members stay listed.
        app.press("label:List layout")?;
        app.wait_for("text:/one\\.png/")?;
        app.wait_for("text:/two\\.png/")?;
        app.press("label:Grid layout")?;
        app.wait_for("text:/two\\.png/")
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("the layout switch keeps the results listed");
}

/// Deletes since a scan add up, trashed, freed and moved bytes are counted
/// apart (the trash still holds its share until it is emptied, a move frees
/// nothing), and a restore starts the count again.
#[test]
fn cleared_adds_rounds_and_restarts_after_a_restore() {
    let first = Cleared::add(None, 2, 100, Disposition::Trash.into());
    assert_eq!(
        first,
        Cleared::Removed {
            files: 2,
            trashed: 100,
            freed: 0,
            moved: 0,
        }
    );
    let second = Cleared::add(Some(first), 1, 50, Disposition::Trash.into());
    assert_eq!(
        second,
        Cleared::Removed {
            files: 3,
            trashed: 150,
            freed: 0,
            moved: 0,
        }
    );
    let mixed = Cleared::add(Some(second), 1, 10, Disposition::Permanent.into());
    assert_eq!(
        mixed,
        Cleared::Removed {
            files: 4,
            trashed: 150,
            freed: 10,
            moved: 0,
        }
    );
    let moved = Cleared::add(Some(mixed), 2, 7, Went::Moved);
    assert_eq!(
        moved,
        Cleared::Removed {
            files: 6,
            trashed: 150,
            freed: 10,
            moved: 7,
        }
    );
    let restored = Cleared::Restored { files: 3 };
    assert_eq!(
        Cleared::add(Some(restored), 1, 5, Disposition::Trash.into()),
        Cleared::Removed {
            files: 1,
            trashed: 5,
            freed: 0,
            moved: 0,
        }
    );
}

/// Only identical copies can share one file: a hard-link run takes the ticked
/// copies of exact groups and leaves a similar group's copies alone, counted
/// so the confirmation can say so.
#[test]
fn link_plan_leaves_similar_groups_alone() {
    let exact = group(
        1,
        vec![
            member("keep.jpg", 10, true, None),
            member("copy.jpg", 10, false, None),
        ],
    );
    let mut similar = group(
        2,
        vec![
            member("photo.png", 20, true, None),
            member("photo.jpg", 12, false, Some(0.98)),
        ],
    );
    similar.similarity = Some(0.98);
    let mut s = AppState {
        groups: vec![exact, similar],
        ..AppState::default()
    };
    actions::reselect_all_dups(&mut s);
    let (links, unlinkable) = actions::link_plan(&s);
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].path, PathBuf::from("copy.jpg"));
    assert_eq!(links[0].keeper, PathBuf::from("keep.jpg"));
    assert_eq!(unlinkable, 1);
}

/// A fixture folder under the temp dir, unique per call.
fn fixture_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "dedupe-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    dir
}

/// Choosing Hard link in the confirmation renames the act everywhere and,
/// confirmed, leaves both paths in place as one file on disk.
#[test]
fn hard_link_choice_replaces_the_marked_copy() {
    let (mut app, _guard) = start();
    let dir = fixture_dir("link-fixture");
    for name in ["one.txt", "two.txt"] {
        std::fs::write(dir.join(name), vec![b'x'; 4096]).expect("fixture file");
    }
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within("text:/group/", std::time::Duration::from_secs(60))?;
        app.press("text:Delete 1 (4.10 KB)")?;
        app.wait_for("text:Move 1 file to the trash?")?;
        app.press("text:Hard link")?;
        app.wait_for("text:Replace 1 file with hard links?")?;
        app.press("text:Link 1")?;
        // The toolbar names the act the dialog was left on.
        app.wait_for_within(
            "text:/Replaced 1 file with hard links/",
            std::time::Duration::from_secs(30),
        )?;
        let (one, two) = (dir.join("one.txt"), dir.join("two.txt"));
        if !(one.is_file() && two.is_file()) {
            return Err("a hard link keeps both paths".to_string());
        }
        if !same_file::is_same_file(&one, &two).map_err(|e| e.to_string())? {
            return Err("the copy should now be the keeper's file".to_string());
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("Hard link replaces the marked copy with a link");
}

/// A cleanup scan's findings can be deleted from the GUI: the bar names the
/// count, the confirmation names the outcome, and only the finding goes.
#[test]
fn cleanup_findings_delete_after_confirmation() {
    let (mut app, _guard) = start();
    let dir = fixture_dir("findings-fixture");
    std::fs::write(dir.join("draft.tmp"), b"leftover bytes").expect("temp file");
    std::fs::write(dir.join("keep.txt"), b"a real document").expect("kept file");
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        // Temp files, deleted permanently: nothing lands in the real trash.
        app.press("label:What to find")?;
        app.press("text:Temp files")?;
        app.wait_for("text:Deleted items")?;
        // Let the select popup's closing surface leave before the next press.
        app.wait_for_gone("text:Big files", std::time::Duration::from_secs(5))?;
        app.press("label:Where deleted files go")?;
        app.press("text:Delete permanently")?;
        app.wait_for_gone("text:Move to trash", std::time::Duration::from_secs(5))?;
        app.press("text:Run cleanup scan")?;
        app.wait_for_within(
            "text:Delete 1 permanently (14 B)",
            std::time::Duration::from_secs(60),
        )?;
        app.press("text:Delete 1 permanently (14 B)")?;
        app.wait_for("text:Delete 1 item permanently?")?;
        if !dir.join("draft.tmp").is_file() {
            return Err("nothing may go before the delete is confirmed".to_string());
        }
        app.press("text:Delete 1 permanently")?;
        app.wait_for_within("text:/Deleted 1 item/", std::time::Duration::from_secs(30))?;
        if dir.join("draft.tmp").exists() {
            return Err("the temp file should be deleted".to_string());
        }
        if !dir.join("keep.txt").is_file() {
            return Err("only the finding may go".to_string());
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("cleanup findings delete after confirmation");
}

/// A clean-up from an earlier session (copies moved aside) is listed on the
/// History page, and Put back… brings it home only after a confirmation that
/// says what comes back.
#[test]
fn history_lists_a_past_run_and_puts_it_back() {
    use crate::history::{Method, NewRun, RunKind, record};
    let dir = fixture_dir("history-fixture");
    let copy = dir.join("copy.txt");
    std::fs::write(&copy, b"same bytes").expect("fixture file");
    let (mut app, _guard) = start_with(|| {
        let engine = crate::hashing::HashEngine::new(crate::cli::HashAlgo::Blake3);
        let mut moved = crate::actions::move_targets(
            &[crate::actions::MoveTarget {
                from: copy.clone(),
                to: dir.join("aside").join("copy.txt"),
                expected_hash: engine.full(&copy).expect("fixture hash"),
                size: 10,
            }],
            &engine,
        );
        record(NewRun {
            kind: RunKind::MoveAside,
            method: Method::Moved,
            roots: &[&dir],
            hash_algo: "blake3",
            bytes: moved.bytes_moved,
            items: std::mem::take(&mut moved.items),
        })
        .expect("the run is recorded");
    });
    let result = (|| {
        app.wait_for("label:History")?;
        app.press("label:History")?;
        app.wait_for("text:/Moved 1 duplicate copy to/")?;
        app.press("text:Put back…")?;
        app.wait_for("text:Put back 1 file?")?;
        if copy.exists() {
            return Err("nothing may move before the restore is confirmed".to_string());
        }
        app.press("text:Put back 1")?;
        app.wait_for_within("text:All back", std::time::Duration::from_secs(30))?;
        if std::fs::read(&copy).map_err(|e| e.to_string())? != b"same bytes" {
            return Err("the copy should be back at its own path".to_string());
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("History puts a past run back");
}

/// The report's file type decides its format, so a CSV export is CSV.
#[test]
fn report_format_follows_the_chosen_extension() {
    use actions::{ReportFormat, report_format};
    assert_eq!(report_format(Path::new("r.csv")), ReportFormat::Csv);
    assert_eq!(report_format(Path::new("r.HTML")), ReportFormat::Html);
    assert_eq!(report_format(Path::new("r.htm")), ReportFormat::Html);
    assert_eq!(report_format(Path::new("r.json")), ReportFormat::Json);
    assert_eq!(report_format(Path::new("report")), ReportFormat::Json);
}

/// The part of a picture a pane shows under a lens, as fractions of its
/// width and height: `(left, top, right, bottom)`.
fn visible(frame: crate::ui::compare::Frame, lens: crate::ui::compare::Lens) -> [f32; 4] {
    let scale = frame.scale(lens);
    let (x, y) = frame.offset(lens);
    let (w, h) = (frame.picture.0 * scale, frame.picture.1 * scale);
    [
        -x / w,
        -y / h,
        (frame.view.0 - x) / w,
        (frame.view.1 - y) / h,
    ]
}

/// Zooming one pane moves the other with it: one lens drives both, so a
/// photo re-saved at half the size shows the same region as its original,
/// and the point under the wheel stays under it.
#[test]
fn the_compare_lens_keeps_both_panes_on_the_same_region() {
    use crate::ui::compare::{Frame, Lens, ZOOM_STEP};
    let big = Frame {
        view: (400.0, 300.0),
        picture: (4000.0, 3000.0),
    };
    let small = Frame {
        view: (400.0, 300.0),
        picture: (2000.0, 1500.0),
    };
    let at = (100.0, 75.0);
    let mut lens = Lens::default();
    for _ in 0..6 {
        lens = lens.zoomed(big, ZOOM_STEP, at);
    }
    assert!(lens.zoom > 3.0, "six notches zoom in: {lens:?}");
    let (a, b) = (visible(big, lens), visible(small, lens));
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() < 1e-4, "panes drifted apart: {a:?} vs {b:?}");
    }
    // The picture point under the pointer did not move.
    let under = |frame: Frame, lens: Lens| {
        let scale = frame.scale(lens);
        let (x, _) = frame.offset(lens);
        (at.0 - x) / (frame.picture.0 * scale)
    };
    let before = under(big, Lens::default());
    assert!((under(big, lens) - before).abs() < 1e-4);
    // A drag moves both the same way, and never past the picture's edge.
    let panned = lens.panned(big, (10_000.0, 0.0));
    assert!(
        visible(big, panned)[0].abs() < 1e-4,
        "held at the left edge"
    );
    assert!(visible(small, panned)[0].abs() < 1e-4);
    // 100% shows the lead pane pixel for pixel; Fit is the whole picture.
    assert!((big.scale(lens.actual(big)) - 1.0).abs() < 1e-4);
    assert_eq!(visible(big, Lens::default()), [0.0, 0.0, 1.0, 1.0]);
}

/// The details table names the copy with more detail in words, marks what
/// differs, and leaves out lines neither copy has.
#[test]
fn compare_details_name_the_better_copy_and_skip_empty_lines() {
    use crate::ui::compare::{Facts, fact_rows};
    let mut jpg = member("C:/photos/beach.jpg", 900_000, true, Some(1.0));
    jpg.mtime_secs = Some(1_764_115_200);
    let mut png = member("C:/backup/beach.png", 2_400_000, false, Some(0.97));
    png.mtime_secs = Some(1_764_115_200);
    let jpg_facts = Facts {
        pixels: Some((4032, 3024)),
        format: "JPG".to_string(),
        camera: Some("Canon EOS R6".to_string()),
        taken: Some("2025:11:26 09:30:00".to_string()),
        ..Facts::default()
    };
    let png_facts = Facts {
        pixels: Some((2016, 1512)),
        format: "PNG".to_string(),
        ..Facts::default()
    };
    let rows = fact_rows([&jpg, &png], [&jpg_facts, &png_facts], false);
    let row = |label: &str| rows.iter().find(|r| r.label == label);
    let size = row("Picture size").expect("picture size line");
    assert_eq!(size.values, ["4032 × 3024", "2016 × 1512"]);
    assert_eq!(size.better, Some((0, "More detail")));
    assert!(size.differs());
    assert!(row("Length").is_none(), "photos have no length line");
    assert_eq!(
        row("Taken").expect("date taken").values[0],
        "26 Nov 2025, 09:30"
    );
    assert_eq!(row("Camera").expect("camera").values[1], "—");
    let modified = row("Modified").expect("modified");
    assert_eq!(modified.values[0], "26 Nov 2025");
    assert!(!modified.differs(), "the same day reads as the same");
    assert_eq!(row("Similarity").expect("similarity").values[1], "97%");
    assert_eq!(row("File size").expect("file size").better, None);
}

/// Compare opens with the keeper on the left, steps over groups with
/// nothing to look at, and a keeper swap inside it is the list's own: the
/// delete confirmation follows it and the panes stay where they were.
#[test]
fn compare_swaps_the_keeper_through_the_lists_own_actions() {
    let photos = |index, a: &str, b: &str| {
        let mut g = group(
            index,
            vec![member(a, 100, true, None), member(b, 80, false, Some(0.97))],
        );
        g.similarity = Some(0.97);
        g
    };
    let mut s = AppState {
        groups: vec![
            photos(1, "a.jpg", "a.png"),
            group(
                2,
                vec![
                    member("x.txt", 5, true, None),
                    member("y.txt", 5, false, None),
                ],
            ),
            photos(3, "b.jpg", "b.png"),
        ],
        playing: Some(PathBuf::from("clip.mp4")),
        ..AppState::default()
    };
    actions::reselect_all_dups(&mut s);
    actions::open_compare_in(&mut s, 1);
    let pair = s.comparing.clone().expect("compare opens");
    assert_eq!(pair.left, PathBuf::from("a.jpg"));
    assert_eq!(pair.right, PathBuf::from("a.png"));
    assert_eq!(s.playing, None, "the card's clip stops");

    actions::set_keeper_in(&mut s, 1, Path::new("a.png"));
    assert_eq!(s.comparing, Some(pair), "the panes keep their pictures");
    let plan = actions::confirm_groups(&s);
    assert_eq!(plan[0].keeper, "a.png");
    assert_eq!(plan[0].rows[0].path, PathBuf::from("a.jpg"));

    actions::step_compare_group_in(&mut s, 1);
    assert_eq!(s.comparing.as_ref().map(|c| c.group), Some(3));
    assert_eq!(actions::compare_position(&s), Some((2, 2)));
    actions::step_compare_group_in(&mut s, 1);
    assert_eq!(
        s.comparing.as_ref().map(|c| c.group),
        Some(3),
        "stays at the end"
    );
    actions::step_compare_group_in(&mut s, -1);
    let back = s.comparing.clone().expect("still open");
    assert_eq!(back.group, 1);
    assert_eq!(back.left, PathBuf::from("a.png"), "the new keeper leads");
}

/// The real window: a scan of one photo saved as JPEG and PNG offers
/// Compare, the view opens over the list, and Close puts the list back.
#[test]
fn compare_opens_from_a_similar_photo_group_and_closes() {
    let (mut app, _guard) = start();
    let dir = std::env::temp_dir().join(format!(
        "dedupe-compare-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("fixture dir");
    let picture = image::RgbImage::from_fn(64, 48, |x, y| {
        image::Rgb([(x * 4) as u8, (y * 5) as u8, ((x + y) * 2) as u8])
    });
    picture.save(dir.join("beach.png")).expect("write png");
    picture.save(dir.join("beach.jpg")).expect("write jpg");
    let result = (|| {
        app.wait_for("text:Scan a folder")?;
        let mut pasted = nsh_core::PasteEvent::default();
        pasted.text = dir.display().to_string();
        app.paste("text:Scan a folder", &pasted)?;
        app.press("label:Add folder")?;
        app.wait_for("label:Remove folder")?;
        app.press("text:Scan for duplicates")?;
        app.wait_for_within("text:/group/", std::time::Duration::from_secs(60))?;
        app.press("text:Compare")?;
        app.wait_for("text:Compare copies")?;
        app.wait_for("text:Reclaimable in this group")?;
        app.wait_for("text:Picture size")?;
        app.wait_for("text:64 × 48")?;
        app.press("text:Close")?;
        for _ in 0..40 {
            if !app.shows("Compare copies") {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Err("Close did not dismiss the compare view".to_string())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.expect("compare opens on the photo pair and closes");
}
