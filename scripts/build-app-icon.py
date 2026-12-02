#!/usr/bin/env python3
"""Build the original SVG-matched app mark with the native macOS renderer/tools."""
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
assets = root / "apps/editor/assets"
with tempfile.TemporaryDirectory(prefix="rig-lab-icon-") as temp:
    directory = Path(temp)
    png = directory / "mark.png"
    subprocess.run(["xcrun", "swift", str(root / "scripts/render-app-icon.swift"), str(png)], check=True)
    iconset = directory / "RigLab.iconset"
    iconset.mkdir()
    for size in [16, 32, 128, 256, 512]:
        for scale in [1, 2]:
            target = iconset / f"icon_{size}x{size}{'@2x' if scale == 2 else ''}.png"
            physical = str(size * scale)
            subprocess.run(["/usr/bin/sips", "-z", physical, physical, str(png), "--out", str(target)],
                           check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["/usr/bin/iconutil", "-c", "icns", str(iconset), "-o", str(assets / "RigLab.icns")], check=True)
    (root / "output").mkdir(exist_ok=True)
    shutil.copy2(png, root / "output/ux1-app-icon.png")
print(assets / "RigLab.icns")
