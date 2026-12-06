"""Generate the deterministic 480 × 320 pixel teaching image."""
from pathlib import Path

import numpy as np
from PIL import Image

rng = np.random.default_rng(42)
height, width = 320, 480
y, x = np.mgrid[:height, :width]
seeds = rng.uniform([0, 0], [height, width], size=(72, 2))
distance = np.stack([(x - sx)**2 + (y - sy)**2 for sy, sx in seeds])
grain = distance.argmin(axis=0)
closest = np.partition(distance, 1, axis=0)[:2]
boundary = np.sqrt(closest[1]) - np.sqrt(closest[0])
shade = rng.uniform(78, 194, len(seeds))[grain]
shade -= 66 * np.exp(-boundary / 1.5)
shade += rng.normal(0, 2, (height, width))
Image.fromarray(shade.clip(0, 255).astype("uint8")).save(
    Path(__file__).with_name("phantom.webp"), lossless=True
)
