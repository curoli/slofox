#!/usr/bin/env python3
"""Trace corresponding horizontal silhouette samples from licensed idle art.

No new image is synthesized. At every mesh row, mark both opaque silhouette
edges and a conservative transparent border covering neighboring rows. The live
mesh interpolates matching vertices, rather than extrapolating a face warp
into hair and shoulders. Pillow and NumPy are only needed to regenerate guides.
"""
import json
import re
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1] / "assets" / "avatars" / "cartoon"
STEPS = 48  # Must match the live body mesh.


def trace(alpha, bounds):
    height, width = alpha.shape
    left, top, right, bottom = bounds
    step = (bottom - top) / STEPS
    opaque = []
    for i in range(height):
        xs = np.flatnonzero(alpha[i] >= 128)
        opaque.append((xs[0], xs[-1] + 1) if xs.size else None)
    occupied = [i for i, row in enumerate(opaque) if row is not None]
    if not occupied:
        raise ValueError("Empty silhouette")
    rows = []
    for y in np.linspace(top, bottom, STEPS + 1):
        i = min(height - 1, max(0, round(y * height - 0.5)))
        edge = opaque[i]
        if edge is None:
            # At the transparent crown or bottom, collapse towards the nearest
            # visible row's center, with a nondegenerate one-pixel interval.
            nearest = min(occupied, key=lambda row: abs(row - i))
            c = sum(opaque[nearest]) / 2
            edge = (c - .5, c + .5)
        lo = max(0, int((y - step * 1.1) * height))
        hi = min(height, int((y + step * 1.1) * height) + 1)
        nearby = np.flatnonzero(alpha[lo:hi].max(axis=0) > 0)
        a, b = np.clip(np.array(edge) / width, left, right)
        if b - a < 0.0001:
            raise ValueError("Degenerate silhouette")
        outer_l = max(left, min(a, (nearby[0] - 2) / width)) if nearby.size else a
        outer_r = min(right, max(b, (nearby[-1] + 3) / width)) if nearby.size else b
        # Keep outer cells nondegenerate without expanding beyond image bounds.
        rows.append([round(float(x), 6) for x in (outer_l, a, b, outer_r)])
    return rows


def main():
    path = ROOT / "art.json"
    manifest = json.loads(path.read_text())
    for name, views in manifest["hosts"].items():
        for look, spec in views.items():
            with Image.open(ROOT / f"{name}-art-{look}-idle.png") as image:
                spec["contour"] = trace(np.asarray(image.getchannel("A")), spec["bounds"])
    # Keep each guide on one readable line (and the manifest within the
    # existing 32 KiB local-manifest budget).
    data = json.dumps(manifest, indent=2)
    data = re.sub(r"\[\s+([0-9.]+),\s+([0-9.]+),\s+([0-9.]+),\s+([0-9.]+)\s+\]",
                  r"[\1, \2, \3, \4]", data)
    path.write_text(data + "\n")


if __name__ == "__main__":
    main()
