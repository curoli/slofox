#!/usr/bin/env python3
"""Regenerate the self-contained SVG host logo and its studio PNG.

Inkscape renders the original approved portraits into circular badges; no
external image paths remain in the final SVG, so it also works on GitHub and
the project website.
"""
import base64
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets/studio"
ART = ROOT / "assets/avatars/cartoon"

def render(svg, output, width):
    subprocess.run(
        ["inkscape", str(svg), f"--export-width={width}",
         f"--export-filename={output}"], check=True
    )

def grade_jati(source, target):
    """Match the live Jati face's skin-only olive grade; leave alpha untouched."""
    pixels = np.array(Image.open(source).convert("RGBA"))
    rgb = pixels[..., :3].astype(np.float32) / 255.0
    r, g, b = np.moveaxis(rgb, -1, 0)
    def smooth(x):
        x = np.clip(x, 0.0, 1.0)
        return x*x*(3.0-2.0*x)
    warm = (smooth((r-g-0.045)/0.07)
            * smooth((g-b-0.025)/0.06)
            * smooth((g/np.maximum(r, 0.001)-0.43)/0.13)
            * smooth((r-0.30)/0.25))
    factor = 1.0 - warm[..., None] * (1.0-np.array([0.77, 0.84, 0.86]))
    pixels[..., :3] = np.rint(pixels[..., :3]*factor).astype(np.uint8)
    Image.fromarray(pixels, "RGBA").save(target)

def badge(who, viewbox, dimensions, color):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        svg = tmp / "portrait.svg"
        png = tmp / "portrait.png"
        width, height = dimensions
        source_path = ART / f"{who}-art-front-idle.png"
        if who == "jati":
            graded_path = tmp / "jati-graded.png"
            grade_jati(source_path, graded_path)
            source_path = graded_path
        source = source_path.as_uri()
        svg.write_text(f'''<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="432" height="432" viewBox="{viewbox}">
<rect x="-2000" y="-2000" width="5000" height="5000" fill="{color}"/>
<image x="0" y="0" width="{width}" height="{height}" xlink:href="{source}"/>
</svg>''')
        render(svg, png, 432)
        return base64.b64encode(png.read_bytes()).decode("ascii")

jati = badge("jati", "171 -50 880 880", (1205, 1306), "#326e70")
oli = badge("oli", "220 -64 840 840", (1291, 1218), "#9c513f")
svg = OUT / "slofox-logo.svg"
svg.write_text(f'''<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 240 160" role="img" aria-labelledby="title">
  <title id="title">Slofox · Jati and Oli</title>
  <defs>
    <clipPath id="jati"><circle cx="65" cy="71" r="52"/></clipPath>
    <clipPath id="oli"><circle cx="175" cy="71" r="52"/></clipPath>
  </defs>
  <rect x="2" y="2" width="236" height="156" rx="18" fill="#17232e" stroke="#e2af62" stroke-width="4"/>
  <image x="13" y="19" width="104" height="104" clip-path="url(#jati)" xlink:href="data:image/png;base64,{jati}"/>
  <image x="123" y="19" width="104" height="104" clip-path="url(#oli)" xlink:href="data:image/png;base64,{oli}"/>
  <circle cx="65" cy="71" r="52" fill="none" stroke="#e2af62" stroke-width="1.5"/>
  <circle cx="175" cy="71" r="52" fill="none" stroke="#e2af62" stroke-width="1.5"/>
  <path d="M108 136v7m6-10v13m6-17v21m6-17v13m6-10v7" fill="none" stroke="#e2af62" stroke-width="2.6" stroke-linecap="round"/>
</svg>
''')
subprocess.run(["inkscape", str(svg), "--export-width=960", "--export-background=#26221e",
                "--export-background-opacity=1", f"--export-filename={OUT / 'slofox-logo.png'}"], check=True)
