#!/usr/bin/env python3
"""Fixtures for the macOS/Windows platform checks (.github/workflows/platform-checks.yml).

Usage: fixtures.py OUT_DIR UPDATE_BASE_URL

Writes:
  OUT_DIR/Carpeta con espacios/Ñandú ácido.md   Markdown with spaces and accents in the path
  OUT_DIR/Carpeta con espacios/código fuente.rs  Rust source with the same kind of path
  OUT_DIR/large.md                               ~10.5 MB, 220k lines (the release-check fixture)
  OUT_DIR/mixed-eol.md                           CRLF, LF and CR line endings
  OUT_DIR/update/latest.json                     manifest for version 99.0.0 served at UPDATE_BASE_URL
  OUT_DIR/update/<asset>                         one small asset per platform, with real checksums
"""

import hashlib
import json
import sys
from pathlib import Path

LARGE_LINES = 220_000
LARGE_BYTES = 10_500_000


def write_accented(root: Path) -> None:
    folder = root / "Carpeta con espacios"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "Ñandú ácido.md").write_text(
        "# Ñandú ácido\n\nPárrafo con acentos: canción, pingüino, 日本語, 简体中文.\n\n"
        "- [x] tarea hecha\n- [ ] tarea pendiente\n\n$$E = mc^2$$\n",
        encoding="utf-8",
    )
    (folder / "código fuente.rs").write_text(
        'fn main() {\n    println!("¡Hola, señor!");\n}\n', encoding="utf-8"
    )


def write_large(root: Path) -> None:
    # Pad each line so the file lands near LARGE_BYTES with exactly LARGE_LINES lines.
    width = -(-LARGE_BYTES // LARGE_LINES) - 1
    with open(root / "large.md", "w", encoding="utf-8", newline="\n") as out:
        for number in range(1, LARGE_LINES + 1):
            head = f"Line {number:06} lorem ipsum dolor sit amet "
            out.write((head + "x" * width)[:width] + "\n")


def write_mixed_eol(root: Path) -> None:
    (root / "mixed-eol.md").write_bytes(b"# Mixed\r\nCRLF line\r\nLF line\nCR line\rlast\n")


def write_update(root: Path, base_url: str) -> None:
    folder = root / "update"
    folder.mkdir(parents=True, exist_ok=True)
    names = [
        "MD-View-99.0.0-macOS-arm64.dmg",
        "MD-View-99.0.0-windows-x86_64.msi",
        "MD-View-99.0.0-windows-x86_64.zip",
    ]
    assets = []
    for name in names:
        data = f"platform-check dummy asset {name}\n".encode()
        (folder / name).write_bytes(data)
        assets.append({
            "name": name,
            "url": f"{base_url.rstrip('/')}/{name}",
            "sha256": hashlib.sha256(data).hexdigest(),
            "size": len(data),
        })
    manifest = {"version": "99.0.0", "channel": "stable", "notes": "platform check", "assets": assets}
    (folder / "latest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    root = Path(sys.argv[1])
    root.mkdir(parents=True, exist_ok=True)
    write_accented(root)
    write_large(root)
    write_mixed_eol(root)
    write_update(root, sys.argv[2])
    large = root / "large.md"
    print(f"large.md: {large.stat().st_size} bytes, {LARGE_LINES} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
