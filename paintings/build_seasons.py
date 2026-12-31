"""Build a standalone offline gallery from the two procedural painters."""

import shutil
import sys
from pathlib import Path

import cv2 as cv
import numpy as np

import cedar_seasons
import pond_seasons


def publish(out):
    shutil.copytree("season_gallery", out, dirs_exist_ok=True)
    thumb = out / "thumbs"
    thumb.mkdir(exist_ok=True)
    samples = (11, 29, 54, 66)
    grid = np.full((786, 2430, 3), [239, 246, 248], np.uint8)
    for row, scene in enumerate(("cedar", "pond")):
        for ko in pond_seasons.KOS:
            img = cv.imread(str(out / scene / f"{ko}.png"))
            if img is None or img.shape != (1552, 2400, 3):
                raise ValueError(f"bad plate {scene}/{ko}")
            if not cv.imwrite(
                str(thumb / f"{scene}{ko}.jpg"),
                cv.resize(img, (240, 155), interpolation=cv.INTER_AREA),
            ):
                raise OSError(thumb)
            if ko in samples:
                x, y = samples.index(ko) * 610, row * 398
                grid[y : y + 388, x : x + 600] = cv.resize(
                    img, (600, 388), interpolation=cv.INTER_AREA
                )
    if not cv.imwrite(
        str(out / "four-seasons.jpg"), grid, [cv.IMWRITE_JPEG_QUALITY, 96]
    ):
        raise OSError(out)


if __name__ == "__main__":
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "dist/seasons")
    if tuple(cedar_seasons.PIGMENTS) != pond_seasons.KOS:
        raise ValueError("the two calendars differ")
    cedar_seasons.render(out / "cedar", pond_seasons.KOS)
    pond_seasons.render(out / "pond")
    publish(out)
