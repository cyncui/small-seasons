"""Paint the same bank through eight kō. Colour and leaf loss happen between layers."""

import sys
from math import cos, pi, sin
from pathlib import Path

import cv2 as cv
import numpy as np

from hollow import BLOOM, BRANCH, FERN, LEAF, STONE, TRUNK, hollow
from pool import H, S, W, byte, rgb, xx, yy

# Distance, canopy, moss, exposed bark and a second canopy colour for the
# most exposed sprays. Values are washes from shadow to open paper.
PIGMENTS = {
    11: (
        "39354f 807292 bca5b8 f9d5ce fff3df",
        "744350 b5736b cd8e72 d7bf84 fff2c7",
        "233044 595875 9a9961 d4ce83 fbe6b0",
        "423049 745267 c08775",
        "846e41 b8a277 e2c298 ffdcc7 fff3ee",
    ),
    19: (
        "25374b 49766e 89b9a2 d5e7b3 fffbd4",
        "1f5850 53834b 9fc951 deea72 fff8b8",
        "183543 2b6966 73a147 bacc69 f6ebb4",
        "27253d 694643 c08c5e",
        "356756 68974c a6cf56 fce467 fff5c1",
    ),
    29: (
        "182e4d 215b68 519b96 92ceb1 e5f3cd",
        "093934 1d6d54 309657 8ac750 e8ef78",
        "111f39 175456 29745c 76b466 dce785",
        "221c33 503444 9f6853",
        "204750 32785c 5db455 c0d746 eaf57e",
    ),
    39: (
        "374f68 7193a4 a5bfc8 d4dcdf fbf0dd",
        "174449 36715c 609a7b 9eba75 ecda84",
        "20334e 295462 587c66 8eac68 e5c583",
        "302439 594045 9a7058",
        "334639 456d50 829649 c1b24e efcd6f",
    ),
    52: (
        "293853 586783 9e9396 edc696 ffecd3",
        "4a372b 92722e c8a436 eca845 ffda73",
        "282f4b 555571 948452 c7a55c e8c799",
        "2e2037 67433b a16b50",
        "643044 9f3632 e1522a f58943 ffc758",
    ),
    54: (
        "302644 6a5261 c1845d f5c372 fff1c4",
        "70303b b44025 e48121 ffac23 ffe984",
        "271e33 5b3b4f 994e2e cf8735 fbd470",
        "282035 713934 ca7454",
        "570e31 a41f26 d12d18 fb5d25 ffbc47",
    ),
    59: (
        "352e4b 72677a b1908c e0b994 fce7c6",
        "612132 9b2723 bf391a e3682e fbaa5b",
        "252640 534050 885337 bd7940 dfb887",
        "2a1e31 644844 986a56",
        "7c3e2a 9e561f bf6727 eb8832 f7bf65",
    ),
    66: (
        "343652 626e94 9eabd1 dae1ef fff2dd",
        "45324b 815151 964b31 bf6836 ef984e",
        "283051 454c71 63698a a5969a c7b6af",
        "2a213a 4b384c 95705e",
        "533046 844f42 996037 c57d42 f1b464",
    ),
}


def ramp(hexes):
    samples = np.stack([rgb(c) for c in hexes.split()])
    levels = np.linspace(0, 255, len(samples))
    return np.stack(
        [np.interp(np.arange(256), levels, c) for c in samples.T], axis=1
    ).astype("f")


def blend(a, b, k):
    return a + (b - a) * k[..., None]


class Season:
    def __init__(self, ko):
        self.ko = ko
        self.ramps = [ramp(c) for c in PIGMENTS[ko]]
        rng = np.random.default_rng(2701)

        def grain(w, h):
            return cv.resize(
                rng.standard_normal((h, w), dtype="f"),
                (W, H),
                interpolation=cv.INTER_CUBIC,
            )

        self.tint = grain(10, 7) + 0.42 * grain(38, 28) + 0.17 * grain(160, 110)
        self.stipple = grain(144, 110) + 0.62 * grain(733, 521)
        self.loss = grain(33, 28) + 0.54 * grain(180, 126) + 0.26 * self.stipple

        self.detail_seed = rng.bit_generator.state

    def distance(self, art, ridge):
        self.ridge = ridge
        depth = np.clip((ridge - yy + 10) / 57, 0, 1)
        light = cv.cvtColor(art, cv.COLOR_RGB2GRAY)
        shade = byte(light + self.tint * 9)
        air = self.ramps[0][shade]
        if self.ko == 39:
            bank = np.exp(-(((yy - 290 + self.tint * 12) / 102) ** 2))
            air = blend(air, np.array([230, 231, 220], "f"), bank * 0.56)
        if self.ko == 66:
            air += (
                np.array([23, 26, 31], "f")
                * np.clip(0.35 + self.tint * 0.28, 0, 1)[..., None]
            )
        earth = self.ramps[2][byte(light * 1.16)]
        art[:] = byte(blend(earth, air, depth) * 0.8 + art * 0.2)

    def paint(self, kind, art, under, changed):
        active = changed > 0
        orig = art[active].astype("f")
        strength = cv.cvtColor(art, cv.COLOR_RGB2GRAY)[active].astype("f")
        old = under[active].astype("f")
        tint = self.tint[active]
        ko = self.ko
        air, maple, rock, bark, edge = self.ramps
        if kind in (TRUNK, BRANCH):
            ink = orig * 0.54 + 0.46 * bark[byte(strength * 1.9 - 36)]
            if ko in (11, 39, 66):
                ink = blend(
                    ink, air[byte(strength + 58)], np.clip(0.19 + tint * 0.05, 0, 0.28)
                )
        if kind == STONE:
            ink = rock[byte(strength * 1.17 + tint * 6)] * 0.73 + orig * 0.27
            if ko == 52:
                frost = np.clip(
                    (strength - 120) * 0.012 + 0.18 * self.stipple[active], 0, 0.7
                )
                ink = blend(ink, np.array([213, 216, 233], "f"), frost)
        if kind == FERN:
            ink = 0.17 * orig + rock[byte(strength * 1.22)] * 0.83
            if ko in (11, 59, 66):
                ink = blend(
                    ink,
                    old,
                    np.clip(
                        0.38 + 0.37 * self.loss[active] + (0.39 if ko == 66 else 0),
                        0,
                        1,
                    ),
                )
        if kind == LEAF:
            zone = np.clip(0.44 + 0.68 * tint + 0.31 * (xx[active] / 600 - 1), 0, 1)
            value = byte(strength * 0.96 + 6 + 7 * self.stipple[active])
            ink = blend(maple[value], edge[value], zone) + 0.15 * (
                orig - strength[:, None]
            )
            threshold = {11: 0.92, 59: 0.87, 66: 2.25}.get(ko)
            if threshold is not None:
                keep = np.clip((self.loss[active] - threshold) * 6, 0, 1)
                ink = blend(old, ink, keep)
        if kind == BLOOM:
            ink = orig if ko == 19 else old
        art[active] = byte(ink)

    def accents(self, art, mask):
        ko = self.ko
        r = np.random.default_rng(2701)
        r.bit_generator.state = self.detail_seed

        def mark(x, y, a, b, angle, c):
            cv.ellipse(
                art,
                (int(S * x), int(S * y)),
                (max(1, int(a * S)), max(1, int(b * S))),
                angle,
                0,
                360,
                tuple(float(i) for i in c),
                -1,
                cv.LINE_AA,
            )

        if ko in (11, 29):
            before = art.copy()
        if ko == 11:
            # The cherry is rooted behind the maple and reaches in from the left.
            def limb(x, y, size, angle, depth):
                for _ in range(4):
                    angle += r.normal(0, 0.18)
                    a = x + cos(angle) * size * 0.25
                    b = y + sin(angle) * size * 0.25
                    cv.line(
                        art,
                        (int(x * S), int(y * S)),
                        (int(a * S), int(b * S)),
                        (98, 63, 79),
                        max(1, round(size * 0.066)),
                        cv.LINE_AA,
                    )
                    x, y = a, b
                if depth:
                    for sign in (-1, 1):
                        limb(
                            x,
                            y,
                            size * r.uniform(0.56, 0.83),
                            angle + sign * r.uniform(0.31, 0.84),
                            depth - 1,
                        )
                else:
                    for _ in range(24):
                        a = x + r.normal(0, 18)
                        b = y + r.normal(0, 13)
                        rad = r.uniform(1.4, 5.4)
                        phase = r.uniform(-pi, pi)
                        shade = rgb(
                            r.choice(["fff1e3", "ffe5ea", "ffdae1", "feaaba", "e693ae"])
                        ) + r.normal(0, 15)
                        for i in range(5):
                            angle = phase + 1.257 * i
                            mark(
                                a + rad * cos(angle),
                                b + rad * sin(angle),
                                rad,
                                rad * 0.62,
                                angle * 57.3,
                                shade,
                            )
                        mark(a, b, 1.4, 0.9, 20, rgb("be5362"))

            limb(-20, 202, 194, -0.22, 6)
            limb(424, -33, 136, 0.92, 5)
            limb(135, -20, 104, 1.04, 5)
            for _ in range(180):
                mark(
                    r.normal(380, 195),
                    r.normal(546, 68),
                    r.uniform(1, 5),
                    r.uniform(0.7, 2),
                    r.uniform(-70, 70),
                    rgb("ffdae1"),
                )
        if ko == 29:
            # A few wild irises in the damp pocket beside the rocks.
            from pool import iris, leaf, path, shade

            for _ in range(35):
                x = r.normal(710, 59)
                y = 592 - 0.29 * (x - 710) + r.normal(0, 8)
                for _ in range(5):
                    leaf(
                        x,
                        y,
                        r.uniform(2, 4),
                        r.uniform(21, 69),
                        r.normal(-8, 25),
                        shade("409069", r.normal(0, 20)),
                    )
                if r.random() < 0.45:
                    px = x + r.uniform(-22, 22)
                    py = y - r.uniform(45, 94)
                    path([(x, y), (px, py)], shade("94b154"), 1.7)
                    iris(px, py, r.uniform(0.35, 0.82))
        if ko in (11, 29):
            mask[cv.cvtColor(cv.absdiff(art, before), cv.COLOR_RGB2GRAY) > 0] = BLOOM
        if ko in (52, 54, 59, 66):
            count = {52: 57, 54: 205, 59: 530, 66: 20}[ko]
            for _ in range(count):
                x = r.uniform(0, 1200)
                y = r.uniform(406, 780)
                if y < self.ridge[min(H - 1, int(y * S)), int(x * S)]:
                    continue
                rad = r.uniform(1.6, 8) * y / 725
                c = rgb(
                    r.choice(["c83419", "a83322", "d66620", "ffa42a", "f3cc67"])
                ) * r.uniform(0.54, 1.2)
                a = r.uniform(-pi, pi)
                for i in range(5):
                    t = a + i * 0.62
                    mark(
                        x + cos(t) * rad,
                        y + sin(t) * rad * 0.52,
                        rad,
                        rad * 0.28,
                        t * 57.3,
                        c + r.normal(0, 12),
                    )
        if ko == 66:
            light = cv.cvtColor(art, cv.COLOR_RGB2GRAY)
            top = cv.GaussianBlur(light, (0, 0), 4)
            base = np.clip((yy - self.ridge) / 38 + 0.35 + self.tint * 0.24, 0, 1)
            # Snow catches on upper facets, skipping the rock faces and the cedar bark.
            snow = (
                np.clip(
                    0.74
                    + (top.astype("f") - 79) * 0.015
                    + self.stipple * 0.075
                    + self.loss * 0.12,
                    0,
                    1,
                )
                * base
            )
            snow[mask == TRUNK] = 0
            wood = (mask == BRANCH).astype("uint8")
            upper = cv.dilate(wood, np.ones((8, 3), np.uint8), anchor=(1, 0)) - wood
            snow[mask == BRANCH] = 0
            snow = np.maximum(snow, upper * np.clip(1 + self.stipple * 0.12, 0, 1))
            glint = ramp("585884 8e9eca b8c8e1 dfe9f7 fff8ea fffbf5")[
                byte(54 + top.astype("f") * 0.87 + self.tint * 25 + self.stipple * 9)
            ]
            art[:] = byte(blend(art.astype("f"), glint, snow))


def render(out, numbers):
    out.mkdir(exist_ok=True, parents=True)
    for ko in numbers:
        img = hollow(season=Season(ko))
        if not cv.imwrite(str(out / f"{ko}.png"), img[:, :, ::-1]):
            raise OSError(out)
        print(ko, flush=True)


if __name__ == "__main__":
    render(Path("dist/seasons/cedar"), list(map(int, sys.argv[1:])) or PIGMENTS)
