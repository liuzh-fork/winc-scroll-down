#!/usr/bin/env python3
"""Write `main.binaries` into plugins/scroll-down/plugin.json from built release ZIPs.

Usage: python3 scripts/update_binaries.py <tag> <dist_dir>
Each ZIP must be named scroll-down-<target>.zip for target in:
macos-arm64, macos-x64, linux-arm64, linux-x64, windows-arm64, windows-x64.
"""

import hashlib
import json
import sys
from pathlib import Path

REPO = "liuzh-fork/winc-scroll-down"
PLUGIN = "scroll-down"
TARGETS = [
    "macos-arm64",
    "macos-x64",
    "linux-arm64",
    "linux-x64",
    "windows-arm64",
    "windows-x64",
]


def sha256_of(path: Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit("usage: update_binaries.py <tag> <dist_dir>")
    tag, dist = sys.argv[1], Path(sys.argv[2])
    if not tag or "/" in tag or ".." in tag:
        raise SystemExit(f"invalid tag: {tag!r}")

    manifest_path = Path(__file__).resolve().parent.parent / "plugins" / PLUGIN / "plugin.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))

    binaries = {}
    for target in TARGETS:
        name = f"{PLUGIN}-{target}.zip"
        path = dist / name
        if not path.is_file():
            raise SystemExit(f"missing archive: {path}")
        size = path.stat().st_size
        if not (1 <= size <= 256 * 1024 * 1024):
            raise SystemExit(f"invalid size for {name}: {size}")
        binaries[target] = {
            "url": f"https://github.com/{REPO}/releases/download/{tag}/{name}",
            "sha256": sha256_of(path),
            "size": size,
        }

    manifest["main"]["binaries"] = binaries
    manifest_path.write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"updated {manifest_path} for release {tag}")


if __name__ == "__main__":
    main()
