import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter
from scipy.optimize import lsq_linear

ROOT = Path(__file__).parent.parent
SPECIES = [ROOT / f"src/species/{name}.rs" for name in ("dark_spots", "pale_spots", "banded", "leaf_beetles")]
SIZE = 360
BLUR = 1.4
STRIDE = 2
ROUNDS = 6
OUTLIER = 0.08
PULL = 22.0
DARK = 0.035
LARGEST_SHIFT = 60 / 255
SHOULDER = 0.75
CEILING = 0.985
WORKERS = 3
HEX = re.compile(r"0x([0-9a-f]{6})\b")


def decode(pixels):
    return np.where(pixels <= 0.04045, pixels / 12.92, ((pixels + 0.055) / 1.055) ** 2.4)


def encode(value):
    return np.where(value <= 0.0031308, value * 12.92, 1.055 * np.maximum(value, 0) ** (1 / 2.4) - 0.055)


def load(path):
    pixels = np.asarray(Image.open(path).convert("RGB").resize((SIZE, SIZE), Image.BOX)) / 255.0
    value = np.minimum(decode(pixels), CEILING)
    room = 1 - SHOULDER
    value = np.where(value > SHOULDER, SHOULDER - room * np.log(1 - (value - SHOULDER) / room), value)
    return np.stack([gaussian_filter(value[..., channel], BLUR) for channel in range(3)], -1)


def functions():
    for path in SPECIES:
        text = path.read_text()
        starts = [match.start() for match in re.finditer(r"^pub fn ", text, re.M)] + [len(text)]
        for start, end in zip(starts, starts[1:]):
            yield path, text[start:end]


def weights(probe, name, code, folder):
    target = Path(folder) / f"{name}-{code}"
    subprocess.run([probe, "stills", target, str(SIZE), name], check=True, env={**os.environ, "PROBE_HEX": code})
    return load(next(target.glob("*.png")))[..., 1]


def solve(layers, wanted, current):
    solution = current.copy()
    for channel in range(3):
        trust = np.ones(len(wanted))
        pull = np.full(layers.shape[1], PULL)
        for _ in range(ROUNDS):
            matrix = np.vstack([layers * trust[:, None], np.diag(pull)])
            target = np.concatenate([wanted[:, channel] * trust, pull * current[:, channel]])
            solution[:, channel] = lsq_linear(matrix, target, bounds=(0, 1)).x
            error = np.abs(layers @ solution[:, channel] - wanted[:, channel]) / (wanted[:, channel] + 0.03)
            trust = 1 / (wanted[:, channel] + 0.03) / np.sqrt(1 + (error / OUTLIER) ** 2)
    return solution


def refit(probe, references, index, name, body, folder):
    codes = sorted(set(HEX.findall(body)))
    layers = np.stack([weights(probe, name, code, folder) for code in codes], -1)
    reference = load(references / f"f_{index * 3 + 2:03d}.png")
    rows, columns = np.indices(reference.shape[:2])
    lit = (reference.max(-1) > 0.002) & (layers.sum(-1) > 0.02) & ((rows + columns) % STRIDE == 0)
    current = np.stack([decode(np.array([int(code[i : i + 2], 16) / 255 for i in (0, 2, 4)])) for code in codes])
    solved = encode(solve(layers[lit], reference[lit], current))
    solved = np.where(current.max(-1, keepdims=True) < DARK, encode(current), solved)
    near = np.clip(solved, encode(current) - LARGEST_SHIFT, encode(current) + LARGEST_SHIFT)
    fitted = np.rint(np.clip(near, 0, 1) * 255).astype(int)
    return {code: "".join(f"{value:02x}" for value in color) for code, color in zip(codes, fitted)}


def main():
    probe, references = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
    order = re.findall(r"::(\w+)\(\),", (ROOT / "src/species/mod.rs").read_text())
    bodies = {re.match(r"pub fn (\w+)", body)[1]: (path, body) for path, body in functions()}
    with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(WORKERS) as pool:
        jobs = {
            name: pool.submit(refit, probe, references, index, name.replace("_", "-"), bodies[name][1], folder)
            for index, name in enumerate(order)
        }
        for name, job in jobs.items():
            path, body = bodies[name]
            swap = job.result()
            path.write_text(path.read_text().replace(body, HEX.sub(lambda match: "0x" + swap[match[1]], body)))
            print(name, " ".join(f"{old}>{new}" for old, new in swap.items()))


main()
