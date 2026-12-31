"""A late spring reflection. Paint the water in vertical strokes first, then
break the surface with horizontal marks and bring the near branch into focus."""

import itertools
import math
from functools import cache

import cv2 as cv
import numpy as np

S = 2
W, H = 1200 * S, 776 * S
cv.setNumThreads(3)
POND_SEED = 883
sin, cos = math.sin, math.cos


def set_seed(seed):
    global r, u, n
    r = np.random.default_rng(seed)
    u = r.uniform
    n = r.normal


def noise(w, h):
    return cv.resize(
        r.standard_normal((h, w), dtype="f"), (W, H), interpolation=cv.INTER_CUBIC
    )


def grain():
    return noise(12, 7) * 5 + noise(46, 24) * 4 + noise(177, 112) * 2


def byte(x):
    return np.clip(x, 0, 255).astype("uint8")


@cache
def rgb(c):
    return np.array(list(bytes.fromhex(c)), dtype="f")


def shade(c, lum=0, temperature=0):
    a, b, d = rgb(c) if isinstance(c, str) else c
    return (float(a) + lum + temperature, float(b) + lum, float(d) + lum - temperature)


def dab(x, y, rad, width, angle, c):
    cv.ellipse(
        canvas,
        (round(x * S), round(y * S)),
        (max(1, round(rad * S)), max(1, round(width * S))),
        math.degrees(angle),
        0,
        360,
        c,
        -1,
        cv.LINE_AA,
    )


def path(points, c, width):
    cv.polylines(
        canvas,
        [np.rint(np.array(points) * S).astype("int32")],
        False,
        c,
        max(1, round(width * S)),
        cv.LINE_AA,
    )


def warp(img, x, y):
    return cv.remap(
        img,
        xx * S + x * S,
        yy * S + y * S,
        cv.INTER_LINEAR,
        borderMode=cv.BORDER_REFLECT,
    )


def glaze(img, delta, amount):
    return cv.addWeighted(img, 1 - amount, delta, amount, 0)


def choose(palette):
    return palette[r.integers(len(palette))]


def wash(base, c, x, y, w, h, amount):
    q = np.exp(-(((xx - x) / w) ** 2) - ((yy - y) / h) ** 2)
    base += (rgb(c) - base) * (q * amount)[..., None]


def brush(img, count, angle, length, fat, variance):
    result = img.copy()
    for x, y in zip(r.integers(0, W, count), r.integers(0, H, count)):
        col = shade(img[y, x], n(0, variance), n(0, variance))
        rot = angle + n(0, 0.15)
        size = length * u(0.38, 1.45)
        line = fat * u(0.34, 1.4)
        dx = cos(rot) * size
        dy = sin(rot) * size
        cv.ellipse(
            result,
            (int(x), int(y)),
            (int(size), int(line)),
            math.degrees(rot),
            0,
            360,
            col,
            -1,
            cv.LINE_AA,
        )
        if u() < 0.52:
            offset = sin(rot) * line
            a = cos(rot) * line
            cv.line(
                result,
                (int(x + offset - dx), int(y - a - dy)),
                (int(x + offset + dx * 0.5), int(y - a + dy * 0.5)),
                shade(col, n(0, 17), n(0, 12)),
                1,
                cv.LINE_AA,
            )
    return result


yy, xx = np.mgrid[:H, :W].astype("f") / S


def pond():
    global canvas
    base = np.full((H, W, 3), rgb("536889"), dtype="f")
    for data in [
        ("263f52", 110, 500, 430, 500, 0.94),
        ("344d42", 142, 117, 382, 400, 0.92),
        ("4c765c", 928, 280, 600, 440, 0.88),
        ("272d48", 1190, 320, 259, 540, 1.0),
        ("989fca", 450, 510, 290, 354, 0.85),
        ("bdc8de", 702, 304, 286, 436, 0.97),
        ("fff1c7", 644, 292, 154, 220, 0.89),
        ("6599a9", 605, 677, 228, 207, 0.84),
        ("c49eb6", 819, 586, 181, 229, 0.75),
        ("253858", 975, 813, 315, 243, 0.77),
        ("8dabc9", 273, 132, 125, 300, 0.68),
        ("bacb81", 1002, 54, 233, 214, 0.96),
    ]:
        wash(base, *data)
    w = grain() + noise(31, 5) * 10 + noise(60, 3) * 6
    base += w[..., None]
    base += noise(35, 11)[..., None] * np.array([11, 1, -7], "f")
    base += noise(17, 9)[..., None] * np.array([4, -5, 10], "f")
    canvas = byte(base)
    # Reflections of the far shore drag the embankment colours down into the sky.
    before = canvas.copy()
    for _ in range(95):
        x = u(-10, 1210)
        length = u(75, 670) * (1 - 0.86 * math.exp(-(((x - 672) / 169) ** 2)))
        color = choose(
            ["364853", "424b49", "4c5d73", "576d59", "82908d", "667568", "879661"]
        )
        curve = n(0, 18)
        for j in range(15):
            shift = u(-14, 14)
            y = u(-100, length * 0.5)
            path(
                [
                    (x + shift, y),
                    (x + shift + curve, y + length * 0.4),
                    (x + shift + curve * 1.2, y + length * u(0.45, 0.97)),
                ],
                shade(color, n(0, 18), n(0, 12)),
                u(0.6, 8),
            )
    canvas = glaze(before, canvas, 0.42)
    before = canvas.copy()
    for _ in range(310):
        x = u(-20, 1220)
        y = u(-130, 170) + 65 * cos(0.005 * x)
        if 435 < x < 813:
            y -= 70
        pal = choose(
            [
                "516c55",
                "b4b772",
                "ced995",
                "687653",
                "859450",
                "42516c",
                "738c73",
                "a7936c",
                "466e70",
                "617e96",
            ]
        )
        for _ in range(53):
            dab(
                n(x, 28),
                n(y, 60),
                u(4, 32),
                u(1, 8),
                n(1.5, 0.31),
                shade(pal, n(0, 16), n(0, 17)),
            )
    canvas = glaze(before, canvas, 0.57)
    canvas = glaze(canvas, brush(canvas, 68000, 1.43, 39, 6, 15), 0.67)
    canvas = warp(
        canvas,
        noise(36, 11) * 9 + noise(181, 110) * 2.6 + noise(30, 275) * 3,
        noise(71, 34) * 8 + noise(254, 170) * 2,
    )
    canvas = cv.GaussianBlur(canvas, (0, 0), 2.3)
    before = canvas.copy()
    for j in range(4700):
        x = u(0, 1200)
        y = u(0, 776)
        color = canvas[min(int(y * S), H - 1), min(int(x * S), W - 1)]
        c = shade(color, n(0, 22), n(0, 16))
        dab(x, y, u(2, 26), u(0.28, 1.7), n(0.0, 0.03), c)
    canvas = glaze(before, canvas, 0.47)
    # Counterstrokes of open sky across the reflection.
    for t in range(145):
        x = u(0, 1200)
        y = u(10, 770)
        near = canvas[int(y * S), int(x * S)]
        colour = shade(near, n(7, 19), n(-4, 11))
        for _ in range(r.integers(2, 11)):
            px = n(x, 31)
            py = n(y, 7)
            dab(px, py, u(3, 28), u(0.3, 1.45), n(0, 0.017), shade(colour, n(0, 8)))


def pad(x, y, size, sun, blossom):
    orient = n(0, 0.08)
    c = choose(
        [
            "618563",
            "779582",
            "8a9871",
            "6c9a90",
            "9b986d",
            "49766a",
            "8ba879",
            "5e7686",
            "899383",
        ]
    )
    c = shade(c, 32 * sun + n(0, 9), sun * 18 + n(0, 17))
    # Show a narrow shadow and the turned back edge.
    dab(x - 1, y + size * 0.21, size * 1.05, size * 0.28, orient, shade(c, -62, -21))
    dab(x, y, size, size * u(0.18, 0.37), orient, c)
    for j in range(10):
        t = u(-0.84, 0.84)
        dab(
            x + t * size,
            y + n(-0.04, 0.13) * size + t * orient * size,
            size * u(0.1, 0.35),
            size * u(0.025, 0.1),
            n(orient, 0.15),
            shade(c, n(6, 18), n(0, 10)),
        )
    dab(
        x - size * 0.18,
        y - size * 0.17,
        size * 0.54,
        0.6 + size * 0.033,
        orient,
        shade(c, 41, 13),
    )
    if blossom:
        for k in range(16):
            t = u(-1, 1)
            col = choose(["f8eacb", "efd5dc", "df9ca8", "e2788f", "e6aebc", "ffd6b6"])
            dab(
                x + t * size * 0.26,
                y - size * u(0.13, 0.42),
                size * u(0.13, 0.28),
                size * 0.068,
                1.6 + t * 1.38,
                shade(col, n(0, 12)),
            )
        dab(x, y - size * 0.29, size * 0.1, size * 0.05, 0, shade("fff5a3"))


def pads():
    for x, y, count, sx, sy in [
        (955, 71, 70, 107, 21),
        (1080, 136, 85, 91, 23),
        (744, 161, 38, 58, 18),
        (850, 200, 22, 55, 12),
        (457, 255, 25, 76, 12),
        (286, 282, 29, 56, 19),
        (385, 324, 12, 75, 16),
        (56, 466, 66, 86, 32),
        (214, 518, 27, 76, 20),
        (540, 475, 8, 38, 10),
        (850, 422, 48, 70, 23),
        (1135, 382, 58, 66, 21),
        (980, 480, 24, 66, 26),
        (670, 646, 12, 44, 13),
        (155, 738, 50, 120, 39),
        (28, 666, 25, 70, 32),
    ]:
        for _ in range(count):
            i = n(x, sx)
            j = n(y, sy) + (i - x) * 0.041
            pad(i, j, u(4, 11) * (1 + j * 0.0025), n(0.3, 0.61), u() < 0.105)


def twig(x, y, span, angle, diam, depth):
    pts = [(x, y)]
    for k in range(5):
        angle += n(0.07, 0.27)
        angle += sin(1.54 - angle) * 0.07
        x += span * cos(angle) / 5
        y += span * sin(angle) / 5
        path([pts[-1], (x, y)], shade("4c3540", n(5, 10)), diam)
        pts.append((x, y))
        diam *= 0.92
    if depth:
        for sign in [-1, 1]:
            twig(
                *pts[r.integers(2, 6)],
                span * u(0.51, 0.92),
                angle + sign * u(0.33, 0.85),
                diam * 0.74,
                depth - 1,
            )
    else:
        flowers.append((x, y, angle))


def spray(x, y, angle, colours):
    col = choose(colours)
    mass = shade(col, n(-21, 18), n(0, 10))
    for _ in range(12):
        px = n(x, 7)
        py = n(y, 5.8)
        t = angle + n(0, 1.2)
        dab(px, py, u(2, 6), u(0.9, 3), t, shade(mass, n(0, 19), n(0, 11)))
    for _ in range(5):
        px = n(x, 6)
        py = n(y, 6)
        t = angle + n(0, 1.2)
        highlight = choose(colours)
        for j in range(4):
            dab(
                px + 2.6 * cos(t),
                py + 2.6 * sin(t),
                u(1.3, 3.8),
                u(0.45, 1.7),
                t,
                shade(highlight, n(9, 13), n(0, 8)),
            )
            t += u(1, 1.6)


flowers = []


def cherry():
    cherry_wood()
    cherry_flowers()


def cherry_wood():
    # A lattice of lateral limbs and the first flush of bronze leaf.
    lines = [
        (
            34,
            [
                (-31, 285),
                (59, 238),
                (114, 203),
                (174, 185),
                (230, 121),
                (303, 103),
                (386, 79),
                (452, 13),
                (525, -18),
            ],
        ),
        (
            19,
            [
                (122, 206),
                (191, 218),
                (235, 206),
                (277, 166),
                (376, 151),
                (397, 131),
                (462, 126),
                (518, 103),
                (573, 102),
                (630, 61),
                (689, 47),
                (744, 14),
            ],
        ),
        (
            22,
            [
                (32, 250),
                (55, 198),
                (113, 152),
                (138, 104),
                (203, 67),
                (228, 33),
                (301, -14),
            ],
        ),
        (15, [(308, 95), (364, 107), (410, 87), (490, 72), (535, 22), (588, 0)]),
        (
            11,
            [
                (178, 180),
                (205, 163),
                (198, 138),
                (211, 107),
                (266, 67),
                (357, 22),
                (379, -22),
            ],
        ),
        (
            9,
            [
                (247, 193),
                (301, 202),
                (359, 184),
                (379, 188),
                (428, 230),
                (466, 241),
                (486, 235),
                (511, 241),
            ],
        ),
        (
            10,
            [
                (405, 127),
                (482, 157),
                (532, 158),
                (559, 150),
                (599, 162),
                (640, 149),
                (673, 172),
            ],
        ),
        (
            9,
            [
                (92, 221),
                (123, 235),
                (165, 294),
                (177, 303),
                (236, 312),
                (260, 335),
                (287, 339),
            ],
        ),
        (
            10,
            [
                (589, 94),
                (629, 96),
                (677, 71),
                (752, 69),
                (811, 87),
                (874, 79),
                (945, 40),
            ],
        ),
        (11, [(-41, 280), (24, 320), (77, 325), (98, 354), (136, 366), (156, 400)]),
    ]
    for diameter, pts in lines:
        for i, (a, b) in enumerate(itertools.pairwise(pts)):
            d = diameter * (1 - i / (len(pts) - 1)) ** 1.5
            path([a, b], shade("302b3c"), d)
            for _ in range(12):
                dy = u(-0.51, 0.4) * d
                path(
                    [
                        (a[0], a[1] + dy),
                        ((a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5 + dy + n(0, 1)),
                        (b[0], b[1] + dy * 0.82),
                    ],
                    shade(
                        choose(["48465a", "59384a", "683d3c", "493d38", "515749"]),
                        n(-7, 15) - dy * 1.2,
                    ),
                    u(0.5, 2.4),
                )
            if i > 0 and u() < 0.67:
                twig(*b, u(30, 88), u(-2.1, 1.4), u(1.3, 3.7), 3)
    for _ in range(28):
        twig(u(-30, 690), u(-100, -4), u(46, 115), u(0.0, 2.3), 2.8, 3)


def cherry_flowers():
    for x, y, a in flowers:
        if not (-26 < x < 1200 and -35 < y < 750):
            continue
        for k in range(r.integers(4, 14)):
            d = n(0, 0.82) + a
            dab(
                n(x, 9),
                n(y, 10),
                u(4, 15),
                u(0.75, 3.25),
                d,
                shade(
                    choose(
                        [
                            "73434c",
                            "a25b47",
                            "978744",
                            "9c7050",
                            "d69058",
                            "635a3c",
                            "584e56",
                        ]
                    ),
                    n(0, 18),
                ),
            )
    for x, y, a in flowers:
        if not (-26 < x < 1200 and -35 < y < 750):
            continue
        palette = ["e9b0bd", "fbd5c8", "fadae6", "ffead7", "d198af", "e7c1c9"]
        if sin(x * 0.024) * cos(y * 0.019) + n(0, 0.39) > 0.38:
            palette = ["c390a7", "a7718d", "db8c8c", "f3b5a6", "c59fac"]
        if u() < 0.65:
            for _ in range(r.integers(1, 4)):
                spray(n(x, 13), n(y, 10), a, palette)
    # Small stars of anthers against darker sprays.
    for x, y, a in flowers:
        if not (-26 < x < 1200 and -35 < y < 750) or u() < 0.87:
            continue
        for i in range(r.integers(2, 6)):
            px = n(x, 7)
            py = n(y, 7)
            scale = u(0.3, 1.05)
            for j in range(5):
                t = a + 1.257 * j
                dab(
                    px + 3.5 * scale * cos(t),
                    py + 3.5 * scale * sin(t),
                    u(2, 4) * scale,
                    u(1.25, 3) * scale,
                    t,
                    shade(choose(["fff0dd", "ffd9da", "eab6d2", "f8c7c7"]), n(0, 15)),
                )
            dab(px, py, scale * 1.8, scale * 1.5, a, shade("bb514f"))
            dab(px + 0.25, py + 0.4, 0.6, 0.7, a, shade("fed893"))
    for _ in range(630):
        x = u(0, 750)
        y = u(0, 650)
        if u() > 0.75 - y / 1350:
            continue
        dab(
            x,
            y,
            u(0.7, 3.1),
            u(0.33, 1.7),
            u(-2, 2),
            shade(choose(["ffcebe", "ebbbd2", "fff5eb", "fea4ac"]), n(0, 14)),
        )


def leaf(x, y, w, h, lean, col):
    # The folded blade flashes on one side only.
    left = []
    right = []
    mid = []
    for t in np.linspace(0, 1, 12):
        a = x + t * lean * (0.3 + t * 0.7)
        b = y - t * h + 0.57 * abs(lean) * t * t * t
        d = w * (1 - t**2)
        mid.append((a, b))
        left.append((a - d, b))
        right.append((a + d, b))
    cv.fillPoly(
        canvas,
        [np.rint(np.array(left + right[::-1]) * S).astype("int32")],
        col,
        cv.LINE_AA,
    )
    if u() < 0.73:
        path(mid, shade(col, n(25, 14), n(6, 18)), u(0.44, 1.6))


def iris(x, y, size):
    # The falls curl down from a pale lip. Three standards lift at the centre.
    base = choose(
        ["493994", "564cac", "7865b6", "5e4785", "605198", "4748a5", "70569d"]
    )
    tilt = n(0, 0.29)

    def spot(px, py, rad, wd, angle, c):
        dx = (px * cos(tilt) - py * sin(tilt)) * size
        dy = (px * sin(tilt) + py * cos(tilt)) * size
        dab(x + dx, y + dy, rad * size, wd * size, angle + tilt, c)

    if u() < 0.23:
        spot(0.2, -4, 11, 2.7, -1.56, shade(base))
        spot(1.5, 2, 8, 1.8, 1.37, shade("75883f"))
        spot(-2, -7, 6, 1.1, 1.67, shade(base, 45))
        return
    for j in [-1, 1, 0]:
        h = u(8, 20)
        for k in range(12):
            t = n(0, 0.22) + j * 0.33
            c = shade(base, n(12, 25), n(-2, 13))
            spot(
                t * h * 0.65,
                -h * u(0.32, 0.84),
                h * u(0.19, 0.58),
                u(0.8, 3.3),
                1.57 + t,
                c,
            )
        spot(
            j * h * 0.24,
            -h * 0.78,
            h * u(0.17, 0.33),
            1.4,
            1.57 + j * 0.52,
            shade(base, 62),
        )
    for j in [-1, 1, 0]:
        reach = u(9, 16)
        drape = u(3, 9) + (6 if j == 0 else 0)
        spot(j * reach, drape, 9, 6.5, 0.2 * j, shade(base, -22))
        for k in range(26):
            t = u(0, 1.17)
            spread = 1 + 2.4 * t
            spot(
                j * reach * t + n(0, spread),
                drape * t * t + n(0, spread * 0.82) - 1,
                u(2, 7),
                u(0.7, 3),
                j * t * 1.56,
                shade(base, n(39 - 43 * t, 19), n(-7, 13)),
            )
        spot(j * reach * 0.4, drape * 0.22, 4, 0.84, j * 0.25, shade("ffe698"))
        spot(j * reach * 0.36, drape * 0.31, 3, 0.76, j * 0.25, shade("ffce54"))
        spot(j * reach * 0.52, drape * 0.32, 3, 0.56, j * 0.25, shade("fbefca"))


def bank():
    for layer in range(4):
        buds = []
        for _ in range(22):
            x = u(682 + layer * 21, 1270)
            y = 900 - (x - 655) * 0.54 + layer * 48
            h = u(47, 176)
            for j in range(16):
                c = choose(
                    [
                        "204755",
                        "293f47",
                        "486652",
                        "3e7567",
                        "648950",
                        "516955",
                        "224f5c",
                        "8a9051",
                        "92a75a",
                    ]
                )
                leaf(
                    x + n(0, 13),
                    y,
                    u(2, 7),
                    h * u(0.6, 1.6),
                    n(-26, 61),
                    shade(c, n(-7, 15), n(-5, 18)),
                )
            if u() < 0.46:
                a = x + u(-58, 18)
                b = y - h * u(1.2, 2.22)
                path(
                    [(x, y), ((a + x) * 0.5 + 9, 0.5 * (b + y)), (a, b)],
                    shade("647c44"),
                    3,
                )
                buds.append((a, b, u(0.63, 1.53)))
        for pos in buds:
            iris(*pos)


def finish():
    global canvas
    canvas = warp(
        canvas,
        noise(210, 140) * 0.55 + noise(820, 511) * 0.23,
        noise(214, 144) * 0.58 + noise(811, 530) * 0.24,
    )
    # Broken dry bristle strokes sit on top of a softer wet-in-wet deposit.
    marks = brush(canvas, 87000, -0.79, 10, 3.25, 18)
    marks = warp(
        marks,
        noise(317, 211) * 1.3 + noise(811, 528) * 0.56,
        noise(347, 236) * 1.15 + noise(811, 518) * 0.6,
    )
    wet = cv.GaussianBlur(canvas, (0, 0), 3.9)
    opacity = np.clip(noise(16, 13) * 0.12 + noise(110, 75) * 0.12 + 0.31, 0.04, 0.85)[
        ..., None
    ]
    base = canvas * (1 - opacity) + wet * opacity
    detail = np.exp(-(((xx - 257) / 207) ** 2) - ((yy - 262) / 165) ** 2) + np.exp(
        -(((xx - 940) / 270) ** 2) - ((yy - 635) / 220) ** 2
    )
    focus = np.clip(detail + noise(14, 10) * 0.14, 0.02, 1)[..., None]
    amount = 0.50 - focus * 0.245
    color = base * (1 - amount) + marks * amount
    color += focus * (canvas.astype("f") - wet) * 0.14
    color += (np.exp(-(((xx - 151) / 210) ** 2) - ((yy - 438) / 163) ** 2))[
        ..., None
    ] * np.array([-13, -13, -2], "f")
    color += np.exp(-(((xx - 900) / 230) ** 2) - ((yy - 750) / 220) ** 2)[
        ..., None
    ] * np.array([-13, -11, 6], "f")
    color += noise(41, 28)[..., None] * np.array([5, 1, -5], "f")
    color += grain()[..., None] * 0.59
    color += (noise(W, H) * 3 + noise(870, 590) * 2)[..., None]
    return byte(color)


class Pool:
    """Hold the brushwork still and interpolate the colour of the light."""

    def __init__(self, noon, mask):
        self.noon = noon
        self.mask = mask
        self.keys = {}

    def _key(self, light, rain):
        if (light, rain) in self.keys:
            return self.keys[(light, rain)]
        # Independent inks preserve the shape of each stroke. The same pool
        # and the same rain rings recur at any point on the path through time.
        water, pads, branch, bank = cv.split(self.mask)
        luma = cv.cvtColor(self.noon, cv.COLOR_RGB2GRAY).astype("f") / 255
        ink = self.noon.astype("f")
        if light:
            glow = np.exp(
                -(((xx - (596 if light < 0 else 714)) / 238) ** 2)
                - ((yy - 378) / 410) ** 2
            )
            glint = np.clip((luma - 0.38) * 1.9, 0, 1)
            reflected = water * (glow * 0.64 + 0.36) * glint
            if light < 0:
                ink *= np.array([0.71, 0.58, 0.79], "f")
                ink += np.array([11, 8, 28], "f")
                ink += reflected[..., None] * np.array([105, 79, 14], "f")
                ink += (glint * (pads * 0.95 + branch * 0.78 + bank * 0.48))[
                    ..., None
                ] * np.array([96, 48, 14], "f")
            else:
                ink *= np.array([0.40, 0.45, 0.66], "f")
                ink += np.array([4, 11, 25], "f")
                ink += reflected[..., None] * np.array([148, 76, 33], "f")
                ink += (glint * (pads * 0.83 + branch * 0.64 + bank * 0.37))[
                    ..., None
                ] * np.array([81, 30, 35], "f")
            ink -= (bank * 0.8 + branch * 0.18)[..., None] * np.array([9, 8, 7], "f")
        if rain:
            grey = cv.cvtColor(ink, cv.COLOR_RGB2GRAY)
            ink *= 0.63
            ink += grey[..., None] * 0.14
            ink += np.array([0, 7, 17], "f")
            haze = (0.4 + 0.6 * np.exp(-(((yy - 30) / 352) ** 2))) * (
                water + 0.82 * pads + 0.18 * branch + 0.15 * bank
            )
            ink += (np.array([133, 161, 181], "f") - ink) * (0.34 * haze[..., None])
            rng = np.random.default_rng(8329)
            rings = np.zeros((H, W), "f")
            for _ in range(153):
                x = int(rng.integers(W))
                y = int(rng.integers(H))
                radius = round((0.25 + y / H) * rng.uniform(9, 58))
                for k in (1.0, 0.72):
                    rx = round(k * radius)
                    ry = max(1, round(rx * 0.23))
                    a = int(rng.integers(360))
                    for d, v in [(2, -19), (0, 53)]:
                        cv.ellipse(rings, (x, y + d), (rx, ry), 0, a, a + 268, v, 1)
            ripple = cv.GaussianBlur(rings, (0, 0), 1.18)
            ink += (water * ripple)[..., None]
        key = byte(ink)
        self.keys[(light, rain)] = key
        return key

    def light(self, sun=0, rain=0):
        """sun goes from -1 at dawn to 0 at noon and +1 at dusk. rain is 0–1."""
        if not (-1 <= sun <= 1 and 0 <= rain <= 1):
            raise ValueError("sun must be within -1 to 1 and rain within 0 to 1")

        def at_time(wet):
            base = self._key(0, wet)
            if not sun:
                return base
            return glaze(base, self._key(1 if sun > 0 else -1, wet), abs(sun))

        clear = at_time(False)
        if not rain:
            return clear
        return glaze(clear, at_time(True), rain)


def paint(seed=POND_SEED):
    """Make the still and cache the surface identities for local relighting."""
    set_seed(seed)
    flowers.clear()
    pond()
    layer = np.zeros((H, W), np.uint8)
    for index, add in enumerate((pads, cherry, bank), start=1):
        before = canvas.copy()
        add()
        layer[cv.cvtColor(cv.absdiff(canvas, before), cv.COLOR_RGB2GRAY) > 0] = index
    noon = finish()
    mask = cv.merge(
        [cv.GaussianBlur((layer == i).astype("f"), (0, 0), 2.0) for i in range(4)]
    )
    return Pool(noon, mask)
