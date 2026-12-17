# Releasing dedupe

Publishing a GitHub Release tagged `vX.Y.Z` runs
[.github/workflows/release.yml](../.github/workflows/release.yml). It builds one
package per target — Windows x86_64, Linux x86_64, macOS Apple silicon and macOS
Intel — publishes the signed update manifest and uploads checksums.

## What the workflow publishes

| Platform | Installer | Updater archive |
| --- | --- | --- |
| Windows | `dedupe-vX.Y.Z-windows-x86_64-setup.exe` (Inno Setup) | `dedupe-vX.Y.Z-windows-x86_64.zip` |
| macOS (Apple silicon) | `dedupe-vX.Y.Z-macos-aarch64.dmg` | `dedupe-vX.Y.Z-macos-aarch64.tar.gz` |
| macOS (Intel) | `dedupe-vX.Y.Z-macos-x86_64.dmg` | `dedupe-vX.Y.Z-macos-x86_64.tar.gz` |
| Linux | `dedupe_X.Y.Z_amd64.deb` | `dedupe-vX.Y.Z-linux-x86_64.tar.gz` |

The `publish` job also attaches:

- `latest.json`: the `nsh-updater` manifest with each archive's size, SHA-256
  and download URL.
- `latest.json.sig`: Ed25519 signature over `latest.json` with the app's update
  signing key; the app verifies it against the public key in
  `assets/updater.json`.
- `SHA256SUMS`, and optionally `SHA256SUMS.asc` when GPG secrets are configured.

## Release signing secrets

Configure these under **Settings → Secrets and variables → Actions**. They are
optional except `UPDATE_SIGNING_KEY`, which the publish job requires.

| Secret | Purpose |
| --- | --- |
| `UPDATE_SIGNING_KEY` | Base64 of the raw 32-byte Ed25519 update signing key. Its public key is in `assets/updater.json` (`publicKey`). |
| `MACOS_CERTIFICATE_P12` | Base64 of the exported **Developer ID Application** certificate `.p12`. |
| `MACOS_CERTIFICATE_PASSWORD` | Export password for that `.p12`. |
| `APPLE_API_KEY_P8` | Base64 of an App Store Connect API key (`.p8`) allowed to notarize. |
| `APPLE_API_KEY_ID` | App Store Connect API key ID. |
| `APPLE_API_ISSUER_ID` | App Store Connect issuer ID. |
| `WINDOWS_CERTIFICATE_PFX` | Base64 of the Windows code-signing certificate `.pfx`. |
| `WINDOWS_CERTIFICATE_PASSWORD` | Password for that `.pfx`. |
| `GPG_PRIVATE_KEY` | Optional: base64 of an ASCII-armored GPG private key for signing `SHA256SUMS`. |
| `GPG_PASSPHRASE` | Optional: passphrase for that GPG key. |

Notes:

- When the macOS secrets are present the app is signed with the hardened
  runtime and a secure timestamp, notarized and stapled, its DMG is signed,
  notarized and stapled, and the stapled app is archived for the updater.
  Without them the app is ad-hoc signed and a warning is printed.
- When the Windows certificate is present, `dedupe.exe` is signed before the
  zip and installer are built, and the installer is signed too. Signing uses
  SHA-256 with DigiCert's timestamp service. Without the certificate the
  executable and installer are unsigned and a warning is printed.
- The update signing key can be rotated by generating a new Ed25519 seed,
  replacing `UPDATE_SIGNING_KEY` in GitHub, and updating `publicKey` in
  `assets/updater.json`. Existing releases signed with the old key will no
  longer verify against a build carrying the new public key.

## Preparing a release

On the repository's default branch, publish a GitHub Release with tag
`vX.Y.Z` (for example `v0.2.0`). The workflow bumps `Cargo.toml`,
`Cargo.lock` and the version in `assets/updater.json` on `main` before building.
The version in `assets/updater.json` must always match `Cargo.toml`; a unit test
(`embedded_update_config_matches_this_build`) checks this.

`workflow_dispatch` with an existing tag re-runs the packaging and manifest for
that release; the tag must already exist and contain this release layout
(`packaging/` and `assets/updater.json`). Older tags can be rebuilt only after
backporting those files.
