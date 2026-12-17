# dedupe

<img src="assets/icons/logo.png" alt="dedupe logo" width="96">

Find exact duplicate files and similar photos or videos across Windows, macOS
and Linux. One binary: run the desktop app, or use the CLI.

## Screenshots

| Home, light | Home, dark |
| --- | --- |
| ![First-run page in light mode](docs/gui-home-light.png) | ![First-run page in dark mode](docs/gui-home-dark.png) |

| Results, light | Results, dark |
| --- | --- |
| ![Duplicate groups in light mode](docs/gui-light.png) | ![Duplicate groups in dark mode](docs/gui-dark.png) |

| Before deleting, light | Before deleting, dark |
| --- | --- |
| ![Delete confirmation in light mode](docs/gui-delete-confirm-light.png) | ![Delete confirmation in dark mode](docs/gui-delete-confirm-dark.png) |

## What it finds

- **Exact duplicates** — same bytes, any name or location.
- **Similar media** — the same image saved as `.png`/`.jpg`, or a video
  re-encoded. Disable with `--exact`.
- **Disk clutter** — empty files/folders, temp files, broken symlinks, wrong
  extensions, bad names, largest files, duplicate folders, duplicate music and
  photo metadata.

## Desktop app

Run `dedupe` with no arguments, or `dedupe --gui`.

1. Add a folder by browsing, pasting a path, or dropping it on the window.
   Press **Scan for duplicates**.
2. Groups show **Reclaimable** space and a green **Keeping** badge with the
   reason. Tick copies to delete; **Keep this one instead** swaps the keeper.
   **Compare** opens a group side by side with synchronized zoom, pan and video
   playback. It shows file details, differences and lets you change the keeper.
   `Left`/`Right` step between groups; `Esc` closes.
3. **Delete** uses the Trash setting: trash or permanent delete. The dialog
   previews every file and offers **Move to folder** and **Hard link** instead.
   **Stop** cancels a scan.
4. **Export report…** saves JSON, CSV or HTML.

Cleanup scans list findings with a confirmed **Delete** action; duplicate
folders stay report-only. **Photo metadata** finds EXIF/XMP in JPEG/PNG and
removes it after confirmation.

**History** records every clean-up from the app and CLI. **Put back…** restores
what it can without overwriting; files from the trash, moved folders and
consolidated folders are restorable, while permanent deletes, hard links and
stripped metadata are not. On macOS, trashed files are restored via the Trash.

Mark folders as **protected** to keep their copies and never delete them. The
keep rule (First, Smallest, Newest, Oldest, Best quality) is chosen on **New
scan**. Original-looking names and locations win ties before alphabetical
order. **Consolidate** gathers one copy of each group into a chosen folder after
confirmation, leaving protected keepers alone. Settings cover scan type, match
mode, image fingerprinting, partial clips, theme and persistence.

## Command line

```sh
dedupe ~/Pictures                              # scan and report
dedupe ~/Photos --delete --trash               # review each group, delete to trash
dedupe /incoming /backup --reference-dir /backup -Dy --trash
dedupe ~/photos --consolidate-dir ~/sorted -y  # gather one copy of everything
dedupe ~/photos --move-dir D:\quarantine -y    # move duplicates aside
dedupe ~/photos --hardlink -y                  # replace copies with hard links
dedupe ~/photos --strip-exif -y                # strip EXIF/XMP in place
dedupe ~/downloads --find empty-dirs -D --trash -y
dedupe ~/music --find music --music-by content # needs FFmpeg
dedupe ~/photos --match fuzzy --fuzzy-threshold 90
dedupe ~/photos --csv report.csv --html report.html
dedupe --history                               # list clean-ups with IDs
dedupe --restore 12 --dry-run                  # preview restore
dedupe --restore 12 -y                         # restore clean-up #12
dedupe --restore 12 ~/Photos/2019 -y           # restore only files under a folder
```

Every changing run prints its clean-up number. `--delete` is permanent unless
`--trash` is given; omit `-y` to review first.

| Flag | What it does |
| --- | --- |
| `--find MODE` | `empty-files`, `empty-dirs`, `big-files`, `temp-files`, `invalid-symlinks`, `broken-files`, `bad-extensions`, `bad-names`, `duplicate-folders`, `music`, `photo-metadata` |
| `--match` | Group by `content` (default), `size`, `name` or `fuzzy` |
| `--similarity PCT` | Image/video similarity threshold (default 97) |
| `--image-hash` | `auto` (dHash), `phash`, `ahash` or `color` |
| `--partial-clips` | Match shorter clips inside longer videos |
| `--trash` / `--dry-run` | Move to trash; or only preview changes |
| `--reference-dir` | Never delete inside this folder (repeatable) |
| `--jobs N` | Worker threads (`0` = all but one core) |
| `--json` / `--csv` / `--html` | Report formats |
| `--history` / `--restore ID` | List clean-ups; restore one |

Reports explain why each keeper stays: in terminal text, `keep_reason` in JSON,
and Keep reason columns in CSV/HTML. `dedupe --help` lists every flag.

## Safety

- Files are re-hashed immediately before removal; changed files are skipped.
- `--reference-dir` and protected folders are never deleted from.
- Deletes ask for confirmation unless `-y`; `--trash` moves files to the system
  trash instead of deleting.
- `--dry-run`, `--move-dir` and `--hardlink` offer non-destructive alternatives.
- Clean-ups are saved to `~/.dedupe/history.json` (newest 200) and restorable
  when possible without overwriting anything.
- Re-scans reuse size + mtime caches in `~/.dedupe/`; `--no-cache` bypasses them,
  `--clear-cache` removes them.

## Build

```sh
.\build.ps1            # Windows: release binary copied to .\dedupe.exe
cargo build --release  # any OS
```

Windows and macOS need Rust only. Linux also needs GTK/GStreamer/Wayland build
packages from [.github/workflows/ci.yml](.github/workflows/ci.yml) (`gcc`, `g++`,
`clang`, `libgtk-4-dev`, `libgstreamer1.0-dev`,
`libgstreamer-plugins-base1.0-dev`, `libwayland-dev`).

FFmpeg is optional: it adds media metadata, video previews/comparison and
`--music-by content` fingerprints.

## Downloads

- **Windows:** `dedupe-v*-windows-x86_64-setup.exe` per-user installer, plus the
  portable `.zip` used for updates.
- **macOS:** `dedupe-v*-macos-aarch64.dmg` for Apple silicon or
  `dedupe-v*-macos-x86_64.dmg` for Intel, each with `dedupe.app` and an
  Applications shortcut, plus the matching `.tar.gz` for updates. CLI:
  `dedupe.app/Contents/MacOS/dedupe`.
- **Linux:** `dedupe_<version>_amd64.deb`, or the portable `.tar.gz`:

```sh
mkdir -p ~/.local/opt ~/.local/bin ~/.local/share/applications \
  ~/.local/share/icons/hicolor/256x256/apps
tar -xzf dedupe-*.tar.gz -C ~/.local/opt
ln -s ~/.local/opt/dedupe/dedupe ~/.local/bin/dedupe
cp ~/.local/opt/dedupe/dedupe.desktop ~/.local/share/applications/
cp ~/.local/opt/dedupe/dedupe.png ~/.local/share/icons/hicolor/256x256/apps/
```

The GUI never opens a terminal window.

## Updates

Packaged copies check the signed `latest.json` manifest on GitHub Releases at
startup and under **Settings → General → Updates**. Updates are verified,
installed and followed by **Restart to update**. System-package installs open
the release page instead. See [docs/releasing.md](docs/releasing.md) for signing
and release keys.

Windows and macOS releases are signed when the repository signing secrets are
configured. Without macOS Developer ID secrets the app is ad-hoc signed and not
notarized; open it with right-click → Open (or clear quarantine with
`xattr -dr com.apple.quarantine dedupe.app`).

## How it works

1. Walk paths and apply type/size/depth/exclude filters.
2. Group by size, collapse hard links, then partial-hash and full-hash remaining
   files (`blake3` by default).
3. Fingerprint images/videos and cluster at the similarity threshold.
4. Report reclaimable space, then delete after a final re-hash.

## Development

```sh
cargo test
cargo clippy --all-targets
```

Commits run `cargo fmt`, `cargo clippy` and file checks through
[prek](https://prek.j178.dev/) (`prek.toml`), matching CI:

```sh
prek install          # run on commit
prek run --all-files  # run everything now
```

## License

MIT. Bundled Inter font is under SIL Open Font License 1.1
(`assets/fonts/OFL.txt`).
