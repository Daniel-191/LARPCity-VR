"""Generate an offline eye view from a rectified RGB frame and aligned metric depth.

Example: python scripts/reproject-eye.py frame.png depth.npy right.png --hfov 90 --offset 0.032
Requires NumPy and Pillow. Depth is camera-forward distance in metres (H x W).
Use the source camera's horizontal field of view in degrees. Offset is measured
from the source eye, positive to the right. Output alpha is zero for holes.
Pass --reference with a rendered target-eye capture of the same static scene
to compare RGB error before and after the warp over the same covered pixels.
For normalized perspective depth, pass --depth-format device or reversed
and give the projection's --near and --far distances in metres.
"""

import argparse
import math

import numpy as np
from PIL import Image


def metric_depth(samples, depth_format, near, far):
    if depth_format == "metric":
        if near is not None or far is not None:
            raise ValueError("Near and far apply only to normalized depth")
        return samples
    if near is None or far is None or not (0 < near < far < math.inf):
        raise ValueError("Normalized depth requires finite planes with 0 < near < far")
    if samples.dtype.kind not in "fiu":
        raise ValueError("Expected numeric normalized depth samples")
    values = samples.astype(np.float64)
    values = np.where((values >= 0) & (values <= 1), values, np.nan)
    # Interpolate reciprocal distance. Keeping both weights avoids
    # cancellation at the far plane when the near/far ratio is small.
    near_weight = values if depth_format == "reversed" else 1 - values
    far_weight = 1 - values if depth_format == "reversed" else values
    return 1 / (near_weight / near + far_weight / far)


def reproject(rgb, depth, hfov, offset):
    height, width = rgb.shape[:2]
    if depth.shape != (height, width):
        raise ValueError("Depth and colour must have matching dimensions")
    if depth.dtype.kind not in "fiu":
        raise ValueError("Depth must contain numeric distances in metres")
    if not (0 < hfov < 180 and math.isfinite(offset)):
        raise ValueError("Expected 0 < hfov < 180 and a finite offset")
    focal_px = width / (2 * math.tan(math.radians(hfov) / 2))
    output = np.zeros((height, width, 4), dtype=np.uint8)
    for y, row in enumerate(depth):
        source = np.flatnonzero(np.isfinite(row) & (row > 0))
        distances = row[source].astype(np.float64)
        with np.errstate(over="ignore"):
            projected = np.rint(source - focal_px * offset / distances)
        visible = (projected >= 0) & (projected < width)
        target = projected[visible].astype(np.intp)
        source = source[visible]
        # For each destination pixel keep the nearest projected surface.
        order = np.lexsort((row[source], target))
        target = target[order]
        first = np.flatnonzero(np.diff(target, prepend=-1))
        output[y, target[first], :3] = rgb[y, source[order[first]]]
        output[y, target[first], 3] = 255
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("colour")
    parser.add_argument("depth", help="NumPy .npy array of aligned depth samples")
    parser.add_argument("output", help="output PNG path")
    parser.add_argument("--hfov", type=float, required=True)
    parser.add_argument("--offset", type=float, required=True)
    parser.add_argument("--reference", help="rendered target-eye capture for comparison")
    parser.add_argument("--depth-format", choices=("metric", "device", "reversed"), default="metric")
    parser.add_argument("--near", type=float, help="near clipping plane in metres")
    parser.add_argument("--far", type=float, help="far clipping plane in metres")
    args = parser.parse_args()
    try:
        with Image.open(args.colour) as image:
            rgb = np.asarray(image.convert("RGB"))
        depth = np.load(args.depth, allow_pickle=False)
        depth = metric_depth(depth, args.depth_format, args.near, args.far)
        output = reproject(rgb, depth, args.hfov, args.offset)
        if args.reference:
            with Image.open(args.reference) as image:
                reference = np.asarray(image.convert("RGB"))
            if reference.shape != rgb.shape:
                raise ValueError("Reference and source must have matching dimensions")
            covered = output[:, :, 3] != 0
            if covered.any():
                target = reference[covered].astype(np.int16)
                baseline_error = np.abs(rgb[covered] - target).mean()
                warped_error = np.abs(output[:, :, :3][covered] - target).mean()
                print(f"Covered-pixel mean absolute RGB error (0-255): "
                      f"source {baseline_error:.3f}, reprojected {warped_error:.3f}")
            else:
                print("No covered pixels for reference comparison")
        Image.fromarray(output).save(args.output, format="PNG")
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")
    print(f"Uncovered pixels: {np.mean(output[:, :, 3] == 0):.2%}")


if __name__ == "__main__":
    main()
