import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter
from scipy.optimize import least_squares

PIXELS_PER_REACH = 300.0
BLUR = 5.0
STRIDE = 7
LIT = 0.004
PERCEPTUAL = 1 / 2.4
MATRIX_PULL = 5.0
FIELD_PULL = 0.4
OUTLIER = 0.06
SPECIES = Path(__file__).parent.parent / "src/species"
TONES = SPECIES / "tones.rs"
POSE = re.compile(r'"([a-z-]+)",\s*\(([\d.]+), ([\d.]+)\),\s*(-?[\d.]+),')


def linear(path):
    pixels = np.asarray(Image.open(path).convert("RGB")) / 255.0
    decoded = np.where(pixels <= 0.04045, pixels / 12.92, ((pixels + 0.055) / 1.055) ** 2.4)
    return np.stack([gaussian_filter(decoded[..., channel], BLUR) for channel in range(3)], -1)


def basis(places, tilt):
    rows, columns = np.mgrid[0:1080, 0:1080] + 0.5
    x, y = columns - places[0], rows - places[1]
    turn = np.radians(-tilt)
    across = np.clip((x * np.cos(turn) - y * np.sin(turn)) / PIXELS_PER_REACH, -1, 1)
    down = np.clip((x * np.sin(turn) + y * np.cos(turn)) / PIXELS_PER_REACH, -1, 1)
    return np.stack([across, down, across**2, across * down, down**2], -1)


def fit(reference, render, places, tilt):
    lit = (reference.max(-1) > LIT) & (render.max(-1) > LIT)
    lit &= (np.add(*np.indices(lit.shape)) % STRIDE) == 0
    wanted, given, field = reference[lit], render[lit], basis(places, tilt)[lit]
    neutral = np.concatenate([np.eye(3).ravel(), np.zeros(15)])
    pull = np.concatenate([np.full(9, MATRIX_PULL), np.full(15, FIELD_PULL)]) * np.sqrt(len(wanted)) * OUTLIER

    def graded(weights):
        mixed = given @ weights[:9].reshape(3, 3).T
        return np.maximum(mixed * np.exp(field @ weights[9:].reshape(5, 3)), 1e-5)

    def residual(weights):
        error = (graded(weights) ** PERCEPTUAL - wanted**PERCEPTUAL) / OUTLIER
        robust = np.sign(error) * np.sqrt(2 * (np.sqrt(1 + error**2) - 1)) * OUTLIER
        return np.concatenate([robust.ravel(), pull * (weights - neutral)])

    return least_squares(residual, neutral, max_nfev=40).x


def poses():
    source = "".join(path.read_text() for path in SPECIES.glob("*.rs"))
    found = {name: tuple(map(float, pose)) for name, *pose in POSE.findall(source)}
    order = re.findall(r"::(\w+)\(\),", (SPECIES / "mod.rs").read_text())
    return [found[name.replace("_", "-")] for name in order]


def rows(weights, columns):
    return ", ".join("[" + ", ".join(f"{value:.3f}" for value in row) + "]" for row in weights.reshape(-1, columns))


def main():
    references, renders = (Path(argument) for argument in sys.argv[1:3])
    lines = ["use crate::tone::Tone;", "", "pub const TONES: [Tone; 22] = ["]
    for index, pose in enumerate(poses()):
        x, y, tilt = pose
        render = linear(next(renders.glob(f"{index:02d}-*.png")))
        weights = fit(linear(references / f"f_{index * 3 + 2:03d}.png"), render, (x, y), tilt)
        lines.append(f"    Tone {{ matrix: [{rows(weights[:9], 3)}], field: [{rows(weights[9:], 3)}] }},")
    TONES.write_text("\n".join([*lines, "];", ""]))


main()
