#!/usr/bin/env python3
"""Generate extra gaze keys from the licensed cartoon source poses.

Requires NumPy, OpenCV, SciPy, Pillow (tested with 2.2.4, 4.10.0,
1.15.3 and 11.1.0 respectively). No external model or input photos are used.
Run pack-cartoon-patches.py afterwards to produce the small speech textures.
"""

import json
from pathlib import Path

import cv2
import numpy as np
from PIL import Image
from scipy.interpolate import RBFInterpolator

ROOT = Path(__file__).resolve().parents[1] / "assets" / "avatars" / "cartoon"
MANIFEST = ROOT / "art.json"
POSE_HEIGHT = 1.20
POSE_BOTTOM = 0.020
FIXED_ANCHORS = np.array([
    [0, 0], [0.5, 0], [1, 0], [0, 0.35], [1, 0.35],
    [0, 0.6], [0.25, 0.62], [0.5, 0.65], [0.75, 0.62], [1, 0.6],
    [0, 1], [0.5, 1], [1, 1],
], dtype=np.float64)


def pose_scale(spec):
    return POSE_HEIGHT / (spec["bounds"][3] - spec["bounds"][1])


def align_image(image, spec, front, output_size):
    """Resample the source onto the front pose's shared world-space canvas."""
    width, height = output_size
    source_width, source_height = image.size
    x, y = np.meshgrid(np.arange(width, dtype=np.float32),
                       np.arange(height, dtype=np.float32))
    front_scale = pose_scale(front)
    source_scale = pose_scale(spec)
    world_x = (x / width - front["anchor_x"]) * front_scale * width / height
    world_y = POSE_BOTTOM + (front["bounds"][3] - y / height) * front_scale
    u = (world_x / (source_scale * source_width / source_height)
         + spec["anchor_x"]) * source_width
    v = (spec["bounds"][3] - (world_y - POSE_BOTTOM) / source_scale) * source_height
    rgba = np.asarray(image.convert("RGBA"), np.float32) / 255.0
    rgba[:, :, :3] *= rgba[:, :, 3:4]
    return cv2.remap(rgba, u.astype(np.float32), v.astype(np.float32),
                     cv2.INTER_LINEAR, borderMode=cv2.BORDER_CONSTANT)


def align_point(point, spec, front, source_size, output_size):
    """Convert a normalized source landmark to the shared canvas."""
    width, height = output_size
    source_width, source_height = source_size
    source_scale = pose_scale(spec)
    front_scale = pose_scale(front)
    x, y = point
    world_x = (x - spec["anchor_x"]) * source_scale * source_width / source_height
    world_y = POSE_BOTTOM + (spec["bounds"][3] - y) * source_scale
    return [world_x / (front_scale * width / height) + front["anchor_x"],
            front["bounds"][3] - (world_y - POSE_BOTTOM) / front_scale]


def prewarp(image, source, target):
    """Inverse smooth landmark warp, with fixed torso/background anchors."""
    height, width = image.shape[:2]
    source = np.vstack([source, FIXED_ANCHORS])
    target = np.vstack([target, FIXED_ANCHORS])
    interpolator = RBFInterpolator(target, source - target,
                                   kernel="thin_plate_spline", smoothing=0.00008)
    x, y = np.meshgrid(np.linspace(0, 1, 160), np.linspace(0, 1, 160))
    grid = np.stack([x, y], axis=-1).reshape(-1, 2)
    delta = interpolator(grid).reshape(160, 160, 2).astype(np.float32)
    delta = cv2.resize(delta, (width, height))
    xx, yy = np.meshgrid(np.arange(width, dtype=np.float32),
                         np.arange(height, dtype=np.float32))
    return cv2.remap(image, xx + delta[:, :, 0] * width,
                     yy + delta[:, :, 1] * height, cv2.INTER_LINEAR,
                     borderMode=cv2.BORDER_CONSTANT)


def optical_flow(first, second):
    """Use dense flow for residual differences after landmark alignment."""
    height, width = first.shape[:2]
    size = (round(width * 640 / height), 640)

    def grayscale(image):
        rgb = image[:, :, :3] + 0.25 * (1 - image[:, :, 3:4])
        resized = (cv2.resize(rgb, size) * 255).astype(np.uint8)
        return cv2.cvtColor(resized, cv2.COLOR_RGB2GRAY)

    solver = cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM)
    solver.setFinestScale(0)
    flow = cv2.resize(solver.calc(grayscale(first), grayscale(second), None),
                      (width, height))
    flow[:, :, 0] *= width / size[0]
    flow[:, :, 1] *= height / size[1]
    return cv2.GaussianBlur(flow, (0, 0), 9)


def warp(image, flow, amount):
    height, width = image.shape[:2]
    x, y = np.meshgrid(np.arange(width, dtype=np.float32),
                       np.arange(height, dtype=np.float32))
    u = x - amount * flow[:, :, 0]
    v = y - amount * flow[:, :, 1]
    sampled = cv2.remap(flow, u, v, cv2.INTER_LINEAR,
                        borderMode=cv2.BORDER_REPLICATE)
    u = x - amount * sampled[:, :, 0]
    v = y - amount * sampled[:, :, 1]
    return cv2.remap(image, u, v, cv2.INTER_LINEAR,
                     borderMode=cv2.BORDER_CONSTANT)


def blend_midpoint(a, b, ab, ba, front_first):
    """Blend premultiplied RGBA and prefer frontal texture on occlusion edges."""
    aw, bw = warp(a, ab, 0.5), warp(b, ba, 0.5)
    rgb_a = aw[:, :, :3] / np.maximum(aw[:, :, 3:4], 1e-6)
    rgb_b = bw[:, :, :3] / np.maximum(bw[:, :, 3:4], 1e-6)
    diff = np.linalg.norm(rgb_a - rgb_b, axis=2) / np.sqrt(3)
    bias = np.clip((diff - 0.10) / 0.22, 0, 1)
    bias = bias * bias * (3 - 2 * bias)
    bias = cv2.GaussianBlur(bias, (0, 0), 7) * np.minimum(aw[:, :, 3], bw[:, :, 3])
    weight = 0.5 + (-1 if front_first else 1) * 0.43 * bias
    result = (1 - weight[:, :, None]) * aw + weight[:, :, None] * bw
    result[:, :, :3] /= np.maximum(result[:, :, 3:4], 1e-6)
    return Image.fromarray((np.clip(result, 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA")


def create_midpoint(host, side, views):
    front = views["front"]
    with Image.open(ROOT / f"{host}-art-front-idle.png") as frontal:
        size = frontal.size
    endpoints = ("left", "front") if side == "left" else ("front", "right")
    aligned, landmarks, source_sizes = [], [], []
    for key in endpoints:
        spec = views[key]
        with Image.open(ROOT / f"{host}-art-{key}-idle.png") as image:
            source_sizes.append(image.size)
            aligned.append(align_image(image, spec, front, size))
            landmarks.append(np.array([align_point(p, spec, front, image.size, size)
                                       for p in spec["landmarks"]]))
    target = (landmarks[0] + landmarks[1]) / 2
    a, b = [prewarp(image, lm, target) for image, lm in zip(aligned, landmarks)]
    ab, ba = optical_flow(a, b), optical_flow(b, a)
    output_size = tuple(round(n * 0.75) for n in size)
    idle = blend_midpoint(a, b, ab, ba, endpoints[0] == "front")
    idle = idle.resize(output_size, Image.Resampling.LANCZOS)
    idle.save(ROOT / f"{host}-art-mid-{side}-idle.png", optimize=True)
    speech = []
    for key, lm in zip(endpoints, landmarks):
        with Image.open(ROOT / "source" / f"{host}-art-{key}-speech.png") as image:
            speech.append(prewarp(align_image(image, views[key], front, size), lm, target))
    spoken = blend_midpoint(*speech, ab, ba, endpoints[0] == "front")
    spoken.resize(output_size, Image.Resampling.LANCZOS).save(
        ROOT / "source" / f"{host}-art-mid-{side}-speech.png", optimize=True)

    def rect_at(name):
        transformed = []
        for key, source_size in zip(endpoints, source_sizes):
            spec = views[key]
            left, top, right, bottom = spec[name]
            transformed.append(np.array([
                *align_point((left, top), spec, front, source_size, size),
                *align_point((right, bottom), spec, front, source_size, size),
            ]))
        return np.clip((transformed[0] + transformed[1]) / 2, 0, 1).tolist()

    # Keep the canonical vertical extent so the source-to-world mapping used
    # for synthesis is identical during playback. Find the horizontal alpha bounds.
    bounds = front["bounds"].copy()
    _, columns = np.where(np.asarray(idle.getchannel("A")) > 8)
    bounds[0] = max(0, float(columns.min()) / output_size[0])
    bounds[2] = min(1, float(columns.max() + 1) / output_size[0])
    patch = rect_at("speech_source_patch")
    return {"bounds": bounds, "anchor_x": front["anchor_x"],
            "face": rect_at("face"), "idle_patch": rect_at("idle_patch"),
            "speech_patch": patch, "speech_source_patch": patch,
            "landmarks": target.tolist()}


def main():
    manifest = json.loads(MANIFEST.read_text())
    for host in ("jati", "oli"):
        for side in ("left", "right"):
            views = manifest["hosts"][host]
            views[f"mid-{side}"] = create_midpoint(host, side, views)
            print(host, side, flush=True)
    MANIFEST.write_text(json.dumps(manifest, indent=2) + "\n")


if __name__ == "__main__":
    main()
