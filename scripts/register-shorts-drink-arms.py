"""Register the approved hand/arm artwork on existing standing canvases.

The source PNGs are the individually isolated arms from the approved toast
drawing, cropped to the same 660x630 detail frame. Each arm is registered
using one uniform scale; its forearm, wrist, hand and glass are never warped.
The existing resting shoulder is blended only into the upper arm.
"""
from pathlib import Path
import numpy as np
from PIL import Image
from scipy.ndimage import map_coordinates
from scipy.interpolate import PchipInterpolator

ROOT = Path(__file__).resolve().parents[1] / 'assets/avatars/shorts'


def rgba(path):
    return np.asarray(Image.open(path).convert('RGBA'), dtype=np.float32) / 255


def premul(a):
    p = a.copy()
    p[..., :3] *= p[..., 3:4]
    return p


def unpremul(p):
    p = np.clip(p, 0, 1)
    rgb = np.divide(p[..., :3], p[..., 3:4], out=np.zeros_like(p[..., :3]), where=p[..., 3:4] > 1e-6)
    return np.round(np.concatenate([rgb, p[..., 3:4]], axis=2).clip(0, 1) * 255).astype(np.uint8)


def smooth(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


for name in ('jati', 'oli'):
    raw = rgba(ROOT / f'{name}-standing-drink-arm-source.png')
    old = rgba(ROOT / f'{name}-standing-arm.png')
    assert raw.shape == (630, 660, 4)
    assert old.shape == (1536, 1024, 4)
    h, w = old.shape[:2]
    yy, xx = np.indices((h, w), dtype=np.float32)
    if name == 'jati':
        sx, sy, tx, ty, scale = 54, 130, 603, 316, .625
        split, start, end = 133, 420, 480
        shoulder_side = np.arange(660)[None, :] < split
    else:
        sx, sy, tx, ty, scale = 581, 12, 376, 305, .59
        split, start, end = 480, 410, 500
        shoulder_side = np.arange(660)[None, :] > split

    def transform(p):
        coords = [(yy - ty) / scale + sy, (xx - tx) / scale + sx]
        return np.stack([map_coordinates(p[..., k], coords, order=1, mode='constant', cval=0) for k in range(4)], axis=2)

    p = premul(raw)
    # This rigid registration applies to the complete hand, glass and elbow.
    moved = transform(p)
    new_upper = transform(p * shoulder_side[..., None])
    prop = transform(p * (~shoulder_side)[..., None])
    old_p = premul(old)
    pose = moved.copy()
    xs = np.arange(w, dtype=np.float32)
    for y in range(end):
        t = float(smooth((y - start) / (end - start)))
        # Retain exact original shoulder pixels until the blend begins.
        if t == 0:
            arm = old_p[y]
        else:
            a = np.flatnonzero(old[y, :, 3] > .5)
            b = np.flatnonzero(new_upper[y, :, 3] > .5)
            if len(a) >= 2 and len(b) >= 2:
                left = a[0] * (1-t) + b[0] * t
                right = a[-1] * (1-t) + b[-1] * t
                def registered(row, bounds):
                    q = bounds[0] + (xs-left) * (bounds[-1]-bounds[0]) / max(1, right-left)
                    return np.stack([np.interp(q, xs, row[:, k], left=0, right=0) for k in range(4)], axis=1)
                arm = registered(old_p[y], a) * (1-t) + registered(new_upper[y], b) * t
            else:
                arm = old_p[y] * (1-t) + new_upper[y] * t
        pose[y] = prop[y] + arm * (1-prop[y, :, 3:4])
    if name == 'jati':
        # The approved shoulder is broader than the shoulder in the toast
        # drawing. Trace a smooth outer upper-arm edge from that fixed
        # shoulder into the elbow, rather than inheriting an abrupt hollow
        # where the two contours meet. Do not touch the forearm/hand/glass.
        edge = PchipInterpolator(
            [420, 435, 450, 465, 480, 490, 499, 504],
            [670, 668, 664, 659, 652, 648, 645, 645],
        )
        for y in range(420, 505):
            pixels = np.flatnonzero(pose[y, :, 3] > .5)
            runs = np.split(pixels, np.flatnonzero(np.diff(pixels) > 1) + 1)
            runs = [r for r in runs if len(r) > 3]
            if len(runs) < 2:
                continue
            left, right = runs[0][0], runs[0][-1]
            next_left = runs[1][0]
            target_right = min(float(edge(y)), float(next_left))
            if target_right <= right:
                continue
            # Stretch only the upper-arm cross-section, anchored at its
            # inner edge. The separately visible forearm wins on overlap.
            upper = pose[y].copy()
            upper[(xs < left-4) | (xs > right+2)] = 0
            rest = pose[y].copy()
            rest[(xs >= left-4) & (xs <= right+2)] = 0
            q = left + (xs-left) * (right-left) / (target_right-left)
            widened = np.stack([np.interp(q, xs, upper[:, k], left=0, right=0) for k in range(4)], axis=1)
            pose[y] = rest + widened * (1-rest[:, 3:4])
    result = unpremul(pose)
    result[result[..., 3] == 0, :3] = 0
    Image.fromarray(result).save(ROOT / f'{name}-standing-drink-arm.png')
