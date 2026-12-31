#!/usr/bin/env python3
"""Renders the SVG icons in Support/ to the PNG and ICNS files the app uses. macOS only."""
from __future__ import annotations

import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SUPPORT = ROOT / "Support"
APP_SVG = SUPPORT / "AppIcon.svg"
SMALL_SVG = SUPPORT / "AppIconSmall.svg"
APP_PNG = SUPPORT / "AppIcon.png"
APP_ICNS = SUPPORT / "AppIcon.icns"
TRAY_SVG = SUPPORT / "TrayIcon.svg"
TRAY_PNG = ROOT / "src-tauri" / "icons" / "tray.png"


def run(*command: object) -> None:
    subprocess.run([str(part) for part in command], check=True, stdout=subprocess.DEVNULL)


def main() -> None:
    run("sips", "-s", "format", "png", APP_SVG, "--out", APP_PNG)
    run("sips", "-s", "format", "png", TRAY_SVG, "--out", TRAY_PNG)

    with tempfile.TemporaryDirectory() as folder:
        iconset = Path(folder) / "AppIcon.iconset"
        iconset.mkdir()
        small_png = Path(folder) / "small.png"
        run("sips", "-s", "format", "png", SMALL_SVG, "--out", small_png)
        for points in (16, 32, 128, 256, 512):
            for scale in (1, 2):
                pixels = points * scale
                suffix = "@2x" if scale == 2 else ""
                output = iconset / f"icon_{points}x{points}{suffix}.png"
                source = small_png if pixels <= 32 else APP_PNG
                run("sips", "-z", pixels, pixels, source, "--out", output)
        run("iconutil", "-c", "icns", iconset, "-o", APP_ICNS)

    for path in (APP_PNG, APP_ICNS, TRAY_PNG):
        print(f"Wrote {path.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
