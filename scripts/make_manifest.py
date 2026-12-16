#!/usr/bin/env python3
"""Write latest.json and latest.json.sig for a dedupe GitHub Release.

The manifest schema and signature framing match `nsh-updater` so installed
copies can verify the release before downloading or installing it.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile

# nsh-updater signs the manifest bytes prefixed with this domain separator so
# the same Ed25519 key cannot sign another kind of document.
SIGNING_CONTEXT = b"nsh-updater-manifest\0"
# PKCS#8 prefix for a raw 32-byte Ed25519 private key seed.
ED25519_PKCS8_PREFIX = bytes.fromhex("302e020100300506032b657004220420")
ARCHIVE_SUFFIXES = (".tar.gz", ".zip")


def platform_key(filename: str, tag: str) -> str:
    prefix = f"dedupe-{tag}-"
    if not filename.startswith(prefix):
        raise SystemExit(f"archive {filename!r} does not start with {prefix!r}")
    rest = filename[len(prefix) :]
    for suffix in ARCHIVE_SUFFIXES:
        if rest.endswith(suffix):
            return rest[: -len(suffix)]
    raise SystemExit(f"archive {filename!r} is not a .tar.gz or .zip file")


def sign_manifest(secret_base64: str, manifest: bytes) -> str:
    seed = base64.b64decode(secret_base64.strip(), validate=True)
    if len(seed) != 32:
        raise SystemExit("update signing key must be 32 bytes of base64")

    framed = SIGNING_CONTEXT + manifest
    with tempfile.TemporaryDirectory() as temp:
        temp_path = pathlib.Path(temp)
        key_path = temp_path / "update-key.der"
        message_path = temp_path / "manifest.bin"
        signature_path = temp_path / "manifest.sig"
        key_path.write_bytes(ED25519_PKCS8_PREFIX + seed)
        message_path.write_bytes(framed)
        subprocess.run(
            [
                "openssl",
                "pkeyutl",
                "-sign",
                "-rawin",
                "-inkey",
                str(key_path),
                "-keyform",
                "DER",
                "-in",
                str(message_path),
                "-out",
                str(signature_path),
            ],
            check=True,
        )
        return base64.b64encode(signature_path.read_bytes()).decode("ascii")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--id", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--repo", required=True, help="owner/repo on GitHub")
    parser.add_argument("--out-dir", required=True)
    parser.add_argument("--notes-file")
    parser.add_argument("--key-file", required=True)
    parser.add_argument("archives", nargs="+")
    args = parser.parse_args()

    out_dir = pathlib.Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    manifest: dict[str, object] = {
        "id": args.id,
        "version": args.version,
        "platforms": {},
    }
    if args.notes_file:
        notes = pathlib.Path(args.notes_file).read_text(encoding="utf-8").strip()
        if notes:
            manifest["notes"] = notes

    platforms: dict[str, dict[str, object]] = {}
    for archive_name in args.archives:
        archive = pathlib.Path(archive_name)
        key = platform_key(archive.name, args.tag)
        if key in platforms:
            raise SystemExit(f"duplicate platform {key!r} in archive list")
        data = archive.read_bytes()
        platforms[key] = {
            "url": f"https://github.com/{args.repo}/releases/download/{args.tag}/{archive.name}",
            "sha256": hashlib.sha256(data).hexdigest(),
            "size": len(data),
        }
    manifest["platforms"] = platforms

    manifest_bytes = (json.dumps(manifest, indent=2) + "\n").encode("utf-8")
    secret = pathlib.Path(args.key_file).read_text(encoding="utf-8")
    signature = sign_manifest(secret, manifest_bytes)

    (out_dir / "latest.json").write_bytes(manifest_bytes)
    (out_dir / "latest.json.sig").write_text(signature + "\n", encoding="utf-8")
    print(f"wrote {out_dir / 'latest.json'} and latest.json.sig ({len(platforms)} platforms)")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(f"openssl failed while signing the manifest: {error}")
