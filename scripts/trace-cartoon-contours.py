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


# Manually matched visible skin boundaries (image-relative x at image-relative
# y). These are semantic anchors, not a color-only segmentation: hair highlights
# and beige shirt pixels must not be mistaken for skin. The neck and collar
# guides continue below the chin where the earlier face-only warp failed.
SKIN = {
    ("jati", "left"): [(.11,.45,.47),(.13,.399,.487),(.16,.366,.524),(.20,.359,.558),(.25,.366,.637),(.28,.361,.634),(.30,.367,.619),(.32,.373,.587),(.34,.384,.585),(.36,.400,.584),(.38,.420,.584),(.395,.460,.585),(.40,.464,.586),(.42,.465,.591),(.44,.452,.600),(.46,.398,.627),(.48,.305,.720)],
    ("jati", "front"): [(.11,.475,.489),(.13,.427,.529),(.16,.389,.563),(.20,.380,.600),(.25,.386,.664),(.28,.390,.651),(.30,.395,.623),(.32,.402,.616),(.34,.412,.608),(.36,.429,.593),(.38,.460,.590),(.395,.471,.589),(.40,.472,.589),(.42,.471,.592),(.44,.456,.600),(.46,.399,.628),(.48,.306,.720)],
    ("jati", "right"): [(.11,.565,.585),(.13,.522,.613),(.16,.479,.637),(.20,.465,.651),(.25,.453,.660),(.28,.411,.665),(.30,.404,.664),(.32,.448,.660),(.34,.462,.651),(.36,.466,.640),(.38,.470,.627),(.395,.471,.596),(.40,.471,.590),(.42,.469,.591),(.44,.456,.598),(.46,.398,.627),(.48,.306,.720)],
    ("oli", "left"): [(.071,.435,.485),(.09,.375,.517),(.11,.367,.532),(.13,.359,.539),(.16,.355,.542),(.20,.356,.551),(.25,.364,.616),(.28,.361,.609),(.30,.365,.580),(.34,.379,.576),(.36,.391,.574),(.38,.410,.573),(.40,.423,.570),(.42,.427,.570),(.44,.439,.570),(.46,.461,.577),(.48,.469,.591),(.50,.476,.609),(.52,.469,.618)],
    ("oli", "front"): [(.071,.465,.512),(.09,.410,.565),(.11,.397,.575),(.13,.391,.582),(.16,.389,.587),(.20,.393,.597),(.25,.397,.637),(.28,.398,.628),(.30,.402,.608),(.34,.415,.597),(.36,.430,.589),(.38,.437,.587),(.40,.436,.584),(.42,.438,.581),(.44,.448,.580),(.46,.476,.584),(.48,.484,.591),(.50,.484,.601),(.52,.471,.610)],
    ("oli", "right"): [(.071,.52,.56),(.09,.460,.59),(.11,.445,.607),(.13,.438,.617),(.16,.435,.623),(.20,.445,.633),(.25,.434,.644),(.28,.410,.650),(.30,.411,.648),(.34,.450,.639),(.36,.453,.627),(.38,.455,.619),(.40,.455,.605),(.42,.455,.603),(.44,.466,.602),(.46,.473,.606),(.48,.486,.611),(.50,.494,.621),(.52,.485,.632)],
    ("jati", "mid-left"): [(.11,.470,.478),(.13,.419,.515),(.16,.380,.552),(.20,.371,.584),(.25,.376,.658),(.28,.379,.647),(.30,.382,.610),(.32,.389,.605),(.34,.399,.596),(.36,.415,.586),(.38,.441,.586),(.395,.466,.587),(.40,.468,.588),(.42,.470,.592),(.44,.456,.600),(.46,.399,.628),(.48,.306,.721)],
    ("jati", "mid-right"): [(.11,.529,.541),(.13,.476,.583),(.16,.432,.609),(.20,.417,.630),(.25,.416,.669),(.28,.414,.661),(.30,.396,.644),(.32,.410,.640),(.34,.437,.632),(.36,.454,.615),(.38,.471,.594),(.395,.473,.593),(.40,.473,.593),(.42,.472,.593),(.44,.457,.601),(.46,.399,.628),(.48,.306,.721)],
    ("oli", "mid-left"): [(.071,.455,.513),(.09,.403,.554),(.11,.389,.563),(.13,.382,.570),(.16,.378,.575),(.20,.381,.582),(.25,.386,.636),(.28,.388,.619),(.30,.391,.598),(.34,.403,.589),(.36,.419,.587),(.38,.433,.584),(.40,.434,.582),(.42,.438,.580),(.44,.449,.580),(.46,.477,.584),(.48,.485,.591),(.50,.484,.601),(.52,.471,.610)],
    ("oli", "mid-right"): [(.071,.481,.535),(.09,.422,.577),(.11,.413,.588),(.13,.407,.597),(.16,.405,.604),(.20,.409,.609),(.25,.413,.632),(.28,.391,.622),(.30,.402,.623),(.34,.432,.612),(.36,.435,.595),(.38,.437,.591),(.40,.436,.587),(.42,.435,.584),(.44,.450,.582),(.46,.477,.586),(.48,.485,.591),(.50,.484,.605),(.52,.471,.615)],

}


def smoothstep(x):
    x = float(np.clip(x, 0, 1))
    return x*x*(3-2*x)


def trace_skin(name, look, bounds, contour):
    anchors = np.array(SKIN[name, look])
    rows = []
    for y, row in zip(np.linspace(bounds[1], bounds[3], STEPS+1), contour):
        left, right = row[1:3]
        width = right-left
        neutral = np.array([left+.30*width,left+.70*width])
        skin = np.array([np.interp(y,anchors[:,0],anchors[:,i]) for i in (1,2)])
        # Outside the head and neckline, continue the original outer-contour
        # map, smoothly returning to fixed relative columns.
        gain = smoothstep((y-(anchors[0,0]-.05))/.05) * (1-smoothstep((y-anchors[-1,0])/.075))
        skin = neutral + gain*(skin-neutral)
        skin = np.clip(skin, left+.025*width, right-.025*width)
        if skin[1]-skin[0] < .025*width:
            middle = np.clip(skin.mean(),left+.05*width,right-.05*width)
            skin = np.array([middle-.015*width,middle+.015*width])
        rows.append([round(float(x),6) for x in skin])
    return rows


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
                spec["inner_contour"] = trace_skin(name, look, spec["bounds"], spec["contour"])
    # Keep each guide on one readable line (and the manifest within the
    # existing 32 KiB local-manifest budget).
    data = json.dumps(manifest, indent=2)
    data = re.sub(r"\[\s+([0-9.]+),\s+([0-9.]+),\s+([0-9.]+),\s+([0-9.]+)\s+\]",
                  r"[\1, \2, \3, \4]", data)
    data = re.sub(r"\[\s+([0-9.]+),\s+([0-9.]+)\s+\]", r"[\1, \2]", data)
    path.write_text(data + "\n")


if __name__ == "__main__":
    main()
