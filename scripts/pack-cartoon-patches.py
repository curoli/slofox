#!/usr/bin/env python3
"""Losslessly crop just the sampled mouth area, preserving the original art.

The runtime stores small PNG textures for speech; retain the full generated
source poses alongside them so the crop can be regenerated without loss.
"""
import json
import math
from pathlib import Path

from PIL import Image

root = Path(__file__).resolve().parents[1] / 'assets' / 'avatars' / 'cartoon'
manifest_path = root / 'art.json'
manifest = json.loads(manifest_path.read_text())
source_dir = root / 'source'
for host, views in manifest['hosts'].items():
    for look, spec in views.items():
        name = f'{host}-art-{look}-speech.png'
        source_view = spec.get("speech_source_view", look)
        if source_view != look and not (look in ("mid-left", "mid-right") and source_view == "front"):
            raise ValueError("Unsupported speech source view")
        with Image.open(source_dir / f"{host}-art-{source_view}-speech.png") as image:
            width, height = image.size
            source = spec.setdefault('speech_source_patch', spec['speech_patch'])
            left, top, right, bottom = source
            x0 = max(0, math.floor(left * width) - 8)
            y0 = max(0, math.floor(top * height) - 8)
            x1 = min(width, math.ceil(right * width) + 8)
            y1 = min(height, math.ceil(bottom * height) + 8)
            patch = image.crop((x0, y0, x1, y1))
            patch.save(root / name, optimize=True)
            with Image.open(root / name) as reloaded:
                assert reloaded.tobytes() == patch.tobytes(), 'lossless crop changed pixels'
            spec['speech_patch'] = [(left * width - x0) / patch.width,
                                    (top * height - y0) / patch.height,
                                    (right * width - x0) / patch.width,
                                    (bottom * height - y0) / patch.height]
manifest_path.write_text(json.dumps(manifest, indent=2) + '\n')
