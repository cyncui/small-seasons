"""Eight daylight studies at one pond. Run beside pool.py and paint sequentially."""

import math
from pathlib import Path

import cv2 as cv
import numpy as np

import pool as p
from pool import S, byte, dab, path, rgb, shade, xx, yy

# pigment washes for the reflected canopy, open sky and deep water
WASHES = {
    11: ("bb9aa3", "ffe4c6", "717cb1"),
    19: ("acc55d", "fff0ad", "237277"),
    29: ("518143", "fff8cc", "3556a5"),
    39: ("709b7b", "fff7df", "6c89a0"),
    52: ("9c6754", "ffe6db", "526998"),
    54: ("e18c25", "ffe5a3", "324966"),
    59: ("705849", "f4cfb5", "364869"),
    66: ("7892b3", "fff3df", "586889"),
}
KOS = tuple(WASHES)
LEAVES = {
    19: "496d49 7fb24d b1cb32 cadd62 99b956 d5c658 306154 95c071",
    29: "264a4a 284f60 467945 378175 567c2e 76963d 8ca239 254442",
    39: "274344 324e45 45634c 578463 638b4f 728359 365462 355043",
    52: "772c34 b84f39 a3583f c8663d eb8557 b57440 757552 58353e",
    54: "a34726 c46426 e79320 efb429 fdc145 ffd951 972c28 e85e20",
    59: "5e353c 7d3e28 984d2b a15330 ca6738 784030 a83722 aa654a",
}


def knock_in(layer):
    mask = cv.cvtColor(layer, cv.COLOR_RGB2GRAY) > 0
    p.canvas[mask] = layer[mask]


def draw_bough():
    p.flowers.clear()
    p.canvas.fill(0)
    p.cherry_wood()
    wood = p.canvas.copy()
    p.cherry_flowers()
    return wood, p.canvas.copy(), list(p.flowers)


class Study:
    def __init__(self, layout=p.POND_SEED):
        self.layout = layout
        p.set_seed(layout)
        p.pond()
        self.water = p.canvas.copy()
        p.canvas.fill(0)
        p.pads()
        self.lilies = p.canvas.copy()
        self.wood, self.blossoms, self.tips = draw_bough()
        p.canvas.fill(0)
        p.bank()
        self.irises = p.canvas.copy()
        self.strokes = p.r.bit_generator.state

    def paint(self, ko):
        if ko not in KOS:
            raise ValueError(ko)
        p.set_seed(self.layout + 200)
        reflection(self.water, ko)
        p.set_seed(self.layout + 400)
        if ko in (19, 29, 39):
            knock_in(self.lilies)
        if ko == 11:
            petals()
        if ko == 19:
            frog_song()
        if ko == 39:
            late_lilies()
            veil(0.77)
        if ko in (52, 54, 59):
            drift(ko)
        if ko == 66:
            ice()
        p.set_seed(self.layout + 600)
        if ko == 11:
            knock_in(self.blossoms)
        else:
            knock_in(self.wood)
            if ko == 66:
                snow(self.wood)
            else:
                canopy(self.tips, ko)
        if ko == 39:
            veil(0.21)
        p.set_seed(self.layout + 800)
        if ko == 29:
            knock_in(self.irises)
        else:
            reeds(ko)
        if ko == 66:
            flurry()
        p.r.bit_generator.state = self.strokes
        return p.finish()


def reflection(original, ko):
    crown, sky, depth = WASHES[ko]
    base = original.astype("f")
    # Seasonal foliage is reflected in long broken passages of colour.
    light = cv.cvtColor(base, cv.COLOR_RGB2GRAY)
    spread = np.exp(-(((xx - 650) / 210) ** 2) - ((yy - 340) / 319) ** 2)
    dark = np.clip((177 - light) / 150, 0, 1)
    rough = p.noise(52, 6) * 0.12 + p.noise(113, 31) * 0.08
    trees = np.clip((0.85 - yy / 657 + rough) * (1 - 0.87 * spread), 0, 0.94)
    if ko in (52, 54, 59, 66):
        trees = np.clip(trees * 1.3, 0, 0.99)

    def stain(c, amt, variation=0.64):
        target = rgb(c) + (light - 128)[..., None] * variation
        base[:] += (target - base) * amt[..., None]

    stain(depth, 0.43 * dark + 0.11)
    stain(crown, trees)
    stain(sky, spread * 0.42)
    if ko == 66:
        stain("bacde1", np.clip(0.63 + rough * 0.55 - spread * 0.43, 0.18, 0.78), 1.04)
    if ko == 52:
        stain("cfddef", np.clip(0.28 + rough * 0.55, 0.05, 0.46), 1.10)
    if ko == 59:
        stain("898696", np.clip(0.2 + rough * 0.25, 0.12, 0.3), 1.2)
    p.canvas = byte(base)
    # Connect the maples on the far shore to the leaves drifting below.
    if ko in (52, 54, 59):
        before = p.canvas.copy()
        for _ in range(195):
            x = p.u(-10, 1220)
            y = p.n(126, 105)
            if 476 < x < 790:
                y -= 100
            col = p.choose(LEAVES[ko].split())
            for k in range(31):
                dab(
                    p.n(x, 24),
                    p.n(y, 61),
                    p.u(5, 32),
                    p.u(1.5, 7),
                    p.n(1.5, 0.26),
                    shade(col, p.n(0, 19), p.n(0, 12)),
                )
        marks = p.warp(p.canvas, p.noise(31, 138) * 6, p.noise(61, 18) * 8)
        p.canvas = p.glaze(before, marks, 0.25 if ko != 54 else 0.46)
    if ko == 59:
        p.canvas = p.warp(p.canvas, p.noise(22, 133) * 12, p.noise(8, 31) * 3)
        for _ in range(2900):
            x = p.u(0, 1200)
            y = p.u(0, 776)
            c = shade(p.canvas[int(y * S), int(x * S)], p.n(0, 22), p.n(0, 6))
            dab(x, y, p.u(6, 49), p.u(0.3, 1.67), p.n(-0.027, 0.035), c)


def petals():
    for x, y in [(122, 486), (263, 547), (388, 578), (57, 708), (293, 690), (577, 319)]:
        for _ in range(57):
            a = p.n(x, 64)
            b = p.n(y, 15) + 19 * math.sin(a * 0.013) + 0.2 * (a - x)
            dab(a, b + 1, 4, 1, 0, shade("6a6b89"))
            dab(
                a,
                b,
                p.u(1.8, 5),
                p.u(0.7, 2.5),
                p.n(0, 0.26),
                shade(p.choose(["fed3cd", "fde9de", "ec95a4"]), p.n(0, 9)),
            )


def frog_song():
    # A frog heard from across the water is mostly a ring in the reflection.
    for x, y, r in [
        (478, 557, 92),
        (488, 561, 53),
        (293, 406, 44),
        (1032, 307, 74),
        (682, 529, 38),
    ]:
        for k in (0.63, 0.96, 1.21):
            for j in (-1, 1):
                angle = p.u(0, 360)
                cv.ellipse(
                    p.canvas,
                    (int(x * S), int(y * S + j * 2)),
                    (int(r * S * k), int(r * S * k * 0.257)),
                    0,
                    angle,
                    angle + p.u(150, 276),
                    shade("dcdca8" if j > 0 else "2c6062"),
                    2,
                    cv.LINE_AA,
                )
    for x, y, d in [(478, 553, 1.18), (293, 405, 0.68)]:
        dab(x, y + 4, 17 * d, 4 * d, 0, shade("274744"))
        dab(x - 6 * d, y, 10 * d, 5 * d, 0.31, shade("62712b"))
        dab(x - 2 * d, y - 3 * d, 8 * d, 4 * d, 0.22, shade("9bab32"))
        dab(x + 4 * d, y, 8 * d, 3.6 * d, 0.03, shade("aec24d"))
        for dx in (-1, 7):
            dab(x + d * dx, y - 4 * d, 3 * d, 3 * d, 0, shade("373e23"))
            dab(x + d * dx, y - 5 * d, 1.4 * d, 1.4 * d, 0, shade("efb72a"))
        dab(x + 3 * d, y + 1 * d, 7 * d, 1 * d, 0.03, shade("f2de99"))


def late_lilies():
    for x, y in [(228, 498), (876, 411), (88, 703), (997, 90), (1026, 145), (578, 485)]:
        for k in range(5):
            a = p.n(x, 31)
            b = p.n(y, 8)
            s = p.u(0.4, 1.3)
            dab(a, b + s * 2, 12 * s, 2 * s, 0, shade("314d51"))
            for j in range(26):
                d = p.u(-1, 1)
                dab(
                    a + d * 9 * s,
                    b - p.u(2, 7) * s,
                    p.u(3, 9) * s,
                    p.u(1, 3) * s,
                    1.6 + d * 1.3,
                    shade(
                        p.choose(["fef7dc", "eee3e0", "f6bfce", "e7547c"]), p.n(0, 11)
                    ),
                )
            dab(a, b - s * 3, 3 * s, s, 0.06, shade("f6b73b"))


def veil(weight):
    # Broad horizontal folds lose the far pads in haze before the near bank.
    amount = np.clip(
        (1.24 - yy / 915 + p.noise(8, 16) * 0.17 + p.noise(26, 31) * 0.04) * weight,
        0.05,
        0.94,
    )
    blur = cv.GaussianBlur(p.canvas, (0, 0), 7).astype("f")
    cloud = rgb("e2e2d8") + p.noise(6, 24)[..., None] * 6
    p.canvas = byte(
        p.canvas * (1 - amount[..., None])
        + (0.2 * blur + 0.8 * cloud) * amount[..., None]
    )


def autumn_leaf(x, y, t, s, col, flat):
    if flat:
        dab(x, y + 2, 1.08 * s, 0.21 * s, 0, shade("48435b"))
    for j in (-2, -1, 0, 1, 2):
        direction = t + j * 0.58
        dx = math.cos(direction)
        dy = math.sin(direction) * (0.39 if flat else 1)
        a = math.atan2(dy, dx)
        length = s * (1 - 0.14 * abs(j)) * math.hypot(dx, dy)
        dab(
            x + dx * s * 0.48,
            y + dy * s * 0.48,
            length * 0.64,
            s * 0.125,
            a,
            shade(col, p.n(0, 12)),
        )
    path(
        [(x, y), (x - 0.52 * s * math.cos(t), y - 0.37 * s * math.sin(t))],
        shade(col, -38),
        0.68,
    )


def drift(ko):
    count = {52: 57, 54: 175, 59: 138}[ko]
    for i in range(count):
        x = p.u(-20, 1220)
        y = 628 + 91 * math.sin(x * 0.008) if i % 2 else 358 + 93 * math.cos(x * 0.006)
        y += p.n(0, 42)
        col = p.choose(LEAVES[ko].split())
        flat = ko != 59 or i % 3
        autumn_leaf(x, y, p.u(-3.14, 3.14), p.u(5, 17), col, flat)
        if ko == 59:
            dab(x + 18, y + 3, p.u(11, 41), 0.87, -0.03, shade(col, 37))


def canopy(tips, ko):
    palette = LEAVES[ko].split()
    for x, y, a in tips:
        if not (-48 < x < 1248 and -60 < y < 776):
            continue
        if ko == 59 and p.u() > 0.088:
            continue
        tone = math.sin(x * 0.031) * math.sin(y * 0.036) + p.n(0, 0.37)
        c = p.choose(palette)
        for j in range(25 if ko != 59 else 6):
            t = a + p.n(0.1, 0.99)
            s = p.u(5, 17)
            px = p.n(x, 11)
            py = p.n(y, 12)
            col = shade(c, p.n(tone * 28, 20), p.n(0, 15))
            dab(px, py, s, s * p.u(0.13, 0.45), t, col)
            dab(
                px + s * 0.11,
                py - s * 0.09,
                s * 0.71,
                p.u(0.35, 1.6),
                t + 0.05,
                shade(col, p.n(25, 13), p.n(9, 11)),
            )
            if ko == 52 and p.u() < 0.19:
                dab(px, py - 1, s * 0.92, p.u(0.48, 2), t, shade("efe4da", p.n(0, 18)))

    if ko == 54:
        # A handful of palmate leaves catch clear of the reflected colour.
        for x, y, t in tips:
            if 0 < x < 1200 and 90 < y < 776 and p.u() < 0.21:
                for j in range(3):
                    autumn_leaf(
                        p.n(x, 14),
                        p.n(y, 16),
                        t + p.n(0.6, 1.4),
                        p.u(9, 18),
                        p.choose(["e3ab2b", "ffd459", "ac3a29", "923229", "e98927"]),
                        False,
                    )


def reeds(ko):
    summer = ko in (19, 39)
    wind = ko == 59
    spring = ko == 11
    if summer or spring:
        palette = "24485a 304e41 658547 80964f 9faa50 447365 356568 4d7553 607947"
    elif ko == 66:
        palette = "858e5c 504035 934e3f 54616d 88948c d6b470 775553"
    else:
        palette = "354649 484142 673e36 9a7636 c6954c b38053 5c5c33 85774c"
    palette = palette.split()
    scale = {11: 0.54, 19: 0.86, 39: 1.03, 52: 0.91, 54: 0.88, 59: 0.82, 66: 0.62}[ko]
    for layer in range(4):
        for _ in range(23):
            x = p.u(671 + layer * 21, 1260)
            y = 898 - (x - 655) * 0.54 + layer * 48
            height = p.u(63, 182) * scale
            for j in range(16):
                c = shade(p.choose(palette), p.n(-8, 14), p.n(-5, 13))
                h = height * p.u(0.63, 1.7)
                lean = p.n(-22, 56) * scale
                if wind:
                    lean -= h * 0.67
                w = p.u(1.4, 5.8)
                a = x + p.n(0, 15)
                p.leaf(a, y, w, h, lean, c)
                if ko == 52:
                    for t in np.linspace(0.58, 1, 9):
                        bx = a + t * lean * (0.3 + t * 0.7)
                        by = y - t * h + 0.57 * abs(lean) * t**3
                        dab(
                            bx,
                            by,
                            2.35,
                            p.u(0.4, 1.9),
                            1.51,
                            shade("d0d8f4", p.n(0, 16)),
                        )
                if ko == 66 and p.u() < 0.39:
                    dab(
                        a + lean,
                        y - h + 0.57 * abs(lean),
                        p.u(3, 12),
                        p.u(1, 4),
                        0,
                        shade("f5f5ed"),
                    )
            if ko in (52, 54, 59, 66):
                for j in range(3):
                    h = p.u(124, 316) * scale
                    lx = x - p.u(19, 92) - (0.74 * h if wind else 0)
                    top = y - h
                    c = shade(
                        p.choose(["776157", "b09063", "c6a973", "574e46"]), p.n(0, 22)
                    )
                    path(
                        [(x, y), (0.57 * x + 0.43 * lx, y - 0.59 * h), (lx, top)],
                        c,
                        p.u(0.6, 2.1),
                    )
                    for i in range(29):
                        t = p.u()
                        ax = lx - (32 if not wind else 77) * t + p.n(0, 2.6)
                        ay = top - 55 * t + 31 * t * t + p.n(0, 2.7)
                        col = shade(
                            "dfd8d1" if ko in (52, 66) else "daba78",
                            p.n(0, 21),
                            p.n(-1, 16),
                        )
                        dab(
                            ax,
                            ay,
                            p.u(3, 8),
                            p.u(0.46, 2.1),
                            0.27 if wind else p.u(-0.2, 1.58),
                            col,
                        )
        if ko == 66:
            for _ in range(280):
                x = p.u(680, 1240)
                y = 856 - (x - 655) * 0.51 + layer * 27 + p.n(0, 22)
                c = shade(
                    p.choose(["b2c4df", "d9e4ee", "eae9ed", "fbf6ee"]), p.n(0, 11)
                )
                dab(x, y, p.u(9, 53), p.u(3, 23), p.n(-0.4, 0.17), c)
    if ko == 66:
        for x, y in [(996, 717), (1122, 651), (921, 731), (1174, 695)]:
            for _ in range(31):
                p.leaf(
                    p.n(x, 12),
                    p.n(y, 7),
                    p.u(1, 3),
                    p.u(13, 37),
                    p.n(0, 19),
                    shade(
                        p.choose(["426256", "889d4d", "657535", "91a863"]), p.n(0, 17)
                    ),
                )
            for _ in range(22):
                dab(
                    p.n(x, 18),
                    p.n(y, 3),
                    p.u(3, 17),
                    p.u(1, 5),
                    p.u(-0.5, 0.3),
                    shade("f7f4ee", p.n(-9, 16)),
                )


def ice():
    before = p.canvas.copy()
    # Floes form along the edge and break apart around the light.
    for x, y, r in [
        (68, 516, 148),
        (195, 721, 210),
        (594, 769, 88),
        (1098, 408, 105),
        (1051, 228, 79),
        (1195, 264, 129),
    ]:
        for _ in range(28):
            cx = p.n(x, r * 0.73)
            cy = p.n(y, r * 0.4)
            c = shade(
                p.choose(["c6dded", "829ab3", "e2deec", "faf4de", "a5bed9"]), p.n(0, 12)
            )
            for j in range(15):
                a = p.n(cx, 25)
                b = p.n(cy, 7)
                dab(
                    a,
                    b,
                    p.u(5, 43),
                    p.u(0.3, 4),
                    p.n(-0.025, 0.031),
                    shade(c, p.n(0, 12)),
                )
            dab(cx - 3, cy - 5, p.u(5, 39), 0.79, -0.02, shade(c, 43))
    p.canvas = p.glaze(before, p.canvas, 0.43)


def snow(wood):
    # On the branch only the upper lip catches snow. A varying thickness
    # leaves patches of bare, dark bark beneath the load.
    bark = cv.cvtColor(wood, cv.COLOR_RGB2GRAY) > 0
    edge = bark & ~np.roll(bark, 2, axis=0)
    ys, xs = np.nonzero(edge)
    for k in p.r.permutation(len(xs))[::3]:
        x, y = xs[k] / S, ys[k] / S
        s = 1.42 + 1.19 * math.cos(x * 0.046) + p.u(0, 1.83)
        if y > 172 and x < 247:
            s *= 1.6
        dab(
            x,
            y - 0.21 * s,
            1.77 * s,
            0.71 * s,
            p.n(-0.24, 0.23),
            shade("a1acca", p.n(0, 14)),
        )
        dab(
            x,
            y - 0.81 * s,
            1.75 * s,
            0.72 * s,
            p.n(-0.24, 0.26),
            shade("f0f1ed", p.n(0, 12)),
        )


def flurry():
    for _ in range(970):
        x = p.u(0, 1200)
        y = p.u(0, 776)
        s = p.u(0.42, 2.7)
        dab(x, y, s, s * 0.91, 0, shade("fffefa", p.n(-12, 12)))


def render(folder, keys=KOS):
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    study = Study()
    for ko in keys:
        frame = study.paint(ko)
        file = folder / f"{ko}.png"
        if not cv.imwrite(str(file), frame[:, :, ::-1]):
            raise OSError(file)
        print(file, flush=True)


if __name__ == "__main__":
    render("dist/seasons/pond")
