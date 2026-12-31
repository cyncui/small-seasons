"""A north-facing bank, painted from the back ridge toward the near ferns."""

import math

import cv2 as cv
import numpy as np

import pool as p
from pool import (
    H,
    S,
    W,
    byte,
    choose,
    cos,
    dab,
    glaze,
    noise,
    path,
    rgb,
    shade,
    sin,
    wash,
    xx,
    yy,
)

TRUNK, STONE, FERN, BRANCH, LEAF, BLOOM = range(1, 7)


def hollow(seed=39, *, season=None):
    p.set_seed(seed)
    n, u = p.n, p.u
    base = np.full((H, W, 3), rgb("778992"), dtype="f")
    for q in [
        ("a8b3d4", 820, 215, 460, 300, 0.86),
        ("fff7bc", 875, 88, 295, 220, 0.94),
        ("486953", 400, 127, 400, 341, 0.76),
        ("35486b", 900, 429, 780, 137, 0.83),
    ]:
        wash(base, *q)
    p.canvas = byte(base + (noise(28, 18) * 9 + noise(86, 46) * 6)[..., None])

    def cluster(x, y, span, palette, angle=-0.45):
        for _ in range(15):
            a = n(x, span * 0.66)
            b = n(y, span * 0.33) + angle * (a - x) * 0.35
            c = choose(palette.split())
            for j in range(10):
                dab(
                    n(a, span * 0.19),
                    n(b, span * 0.12),
                    u(0.04, 0.29) * span,
                    u(0.02, 0.09) * span,
                    n(angle, 0.45),
                    shade(c, n(0, 16), n(0, 15)),
                )

    def trunk(x, y, width, lean, col):
        bend = n(0, 7)

        def point(t, off=0):
            return (
                x
                + lean * t
                + bend * sin(t * 4)
                + off * width * (0.73 + 0.27 * (1 - t) ** 6),
                y - t * (y + 60),
            )

        coords = [point(j / 36) for j in range(37)]
        path(coords, shade(col), width * 1.4)
        for i in range(round(width * 4)):
            side = u(-1, 1)
            a = u(-0.02, 1)
            length = u(0.045, 0.47)
            pts = [point(a + length * j / 6, side + n(0, 0.018)) for j in range(7)]
            path(
                pts,
                shade(col, n(0, 16) + side * 16, n(0, 16)),
                u(0.4, 0.14 * width + 1),
            )
        if width > 16:
            for _ in range(9):
                a = u(-1, 1)
                pts = [
                    point(0.22, a * 0.64),
                    point(0.04, a * 0.94),
                    (x + width * a * 1.72, y + u(5, 18)),
                    (x + width * a * 2.46, y + u(10, 39)),
                ]
                path(pts, shade(col, n(-4, 9)), u(2, width * 0.23))
            for i in range(6):
                a = u(0.35, 0.98)
                z, v = point(a)
                dx = u(32, 163) * p.r.choice([-1, 1])
                dy = u(-57, 53)
                path(
                    [
                        (z, v),
                        (z + dx * 0.22, v + dy * 0.59),
                        (z + dx * 0.65, v + dy * 0.85),
                        (z + dx, v + dy),
                    ],
                    shade(col),
                    u(1, 4),
                )
                path(
                    [
                        (z + dx * 0.55, v + dy * 0.79),
                        (z + dx * 0.77, v + dy * 0.83 - 22),
                    ],
                    shade(col),
                    1,
                )

    for j in range(3):
        prev = p.canvas.copy()
        for _ in range([106, 49, 24][j]):
            x = u(-20, 1220)
            if 718 < x < 963 and u() < 0.78:
                continue
            trunk(
                x,
                n(380, 43) + j * 44,
                u(1, 5) * (j + 1),
                n(22, 37),
                ["778296", "52667a", "403e52"][j],
            )
        for k in range(84):
            x = u(-10, 1210)
            y = u(-15, 361)
            cluster(
                x,
                y,
                u(14, 56),
                "92a866 c3c760 e4cb63 f5e3a4 92b866"
                if x > 647 and y < 217
                else "53786a 3d626d 5b7866 63788a 837c99",
            )
        p.canvas = glaze(prev, p.canvas, [0.32, 0.5, 0.66][j])
    # A long, narrow shaft of sun cuts across the raised bank.
    ridge = (
        283 + xx * 0.23 + 42 * np.sin(xx / 194) + noise(14, 6) * 9 + noise(120, 23) * 5
    )
    band = np.exp(-(((yy - 612 + 0.24 * xx + noise(14, 10) * 22) / 63) ** 2))
    dapple = noise(14, 9) + noise(57, 40) * 0.54 + noise(245, 170) * 0.4
    lit = np.clip(0.37 + 0.21 * dapple + 0.39 * band - 0.63 * (yy - 470) / 390, 0, 1)
    low = np.array([26, 46, 68], "f")
    ground = low + (np.array([117, 158, 90], "f") - low) * lit[..., None]
    ground += (
        np.array([113, 60, -22], "f")
        * (np.clip(1.78 * band + 0.52 * dapple - 0.84, 0, 1))[..., None]
    )
    ground += np.array([-2, 0, 21], "f") * noise(17, 15)[..., None]
    p.canvas = byte(
        p.canvas
        + (ground - p.canvas) * np.clip(0.5 + (yy - ridge) / 34, 0, 1)[..., None]
    )
    surfaces = np.zeros((H, W), np.uint8)
    if season is not None:
        season.distance(p.canvas, ridge)
    under = p.canvas.copy()

    def capture(kind):
        changed = cv.cvtColor(cv.absdiff(p.canvas, under), cv.COLOR_RGB2GRAY)
        if season is not None:
            season.paint(kind, p.canvas, under, changed)
            changed = cv.cvtColor(cv.absdiff(p.canvas, under), cv.COLOR_RGB2GRAY)
        surfaces[changed > 0] = kind
        under[:] = p.canvas

    for x, y, w, lean, col in [
        (416, 410, 26, -71, "413942"),
        (611, 453, 12, 21, "42456a"),
        (641, 454, 10, 12, "686565"),
        (1007, 498, 41, 72, "3a4354"),
        (1123, 534, 24, 53, "373358"),
        (294, 480, 36, -3, "474659"),
        (145, 520, 64, -39, "413e51"),
        (49, 602, 119, 22, "483849"),
    ]:
        trunk(x, y, w, lean, col)
    capture(TRUNK)
    for _ in range(620):
        x = u(0, 1199)
        y = u(241, 775)
        ix, iy = int(x * S), int(y * S)
        if y < ridge[iy, ix] - 8:
            continue
        c = p.canvas[iy, ix].copy()
        for j in range(36):
            dab(
                n(x, 28),
                n(y, 9),
                u(2, 15),
                u(0.5, 3),
                n(-0.28, 0.51),
                shade(c, n(0, 21), n(0, 17)),
            )
    # Lichen and moss catch on the upper planes of the stones.
    for x, y, a in [
        (328, 557, 80),
        (590, 620, 133),
        (795, 630, 77),
        (132, 681, 191),
        (938, 729, 181),
        (535, 800, 154),
        (41, 767, 122),
    ]:
        for _ in range(320):
            t = u(-1, 1)
            h = u(0, 1)
            yt = y + a * (0.35 * t * t - 0.65) + t * a * 0.085
            c = choose(
                (
                    "c2bf66 759340 b6b64c 638140 4c7d54"
                    if h < 0.22
                    else "343958 455369 232d43 344056 554c6a"
                ).split()
            )
            dab(
                x + a * t,
                yt + h * a * 0.66,
                u(5, 29),
                u(2, 11),
                n(-0.26, 0.36),
                shade(c, n(0, 12), n(0, 14)),
            )
    capture(STONE)

    def fronds():
        for x, y, scale in [
            (86, 611, 95),
            (257, 631, 68),
            (416, 697, 119),
            (771, 742, 106),
            (1090, 673, 116),
            (1168, 649, 53),
            (349, 463, 47),
            (893, 545, 63),
            (522, 520, 43),
            (192, 780, 133),
            (24, 764, 104),
        ]:
            for i in range(7):
                dx = u(-1.36, 1.36) * scale
                dy = u(-1.33, -0.57) * scale
                c = choose(["557f53", "75a149", "a2b74e", "2e7067", "66915c", "3d6d64"])
                k = u(0.31, 1.7)
                for t in np.linspace(0, 1, 17):
                    a = x + dx * t**1.2
                    b = y + dy * t + scale * t * t * 0.78
                    phi = math.atan2(dy + 1.56 * t * scale, dx)
                    size = scale * 0.114 * math.sin(t * math.pi) ** 0.69
                    for s in [-1, 1]:
                        d = phi + s * (0.28 + t * 0.95)
                        dab(
                            a + cos(d) * size,
                            b + sin(d) * size,
                            size + 0.4,
                            0.23 + size * 0.068,
                            d,
                            shade(c, n(-6, 8) + t * 22 * k),
                        )

    fronds()
    capture(FERN)
    # A maple reaches sideways through the blue shade.
    tips = []

    def fork(x, y, a, length, w, k):
        for j in range(5):
            a += n(0, 0.16)
            b = x + cos(a) * length * 0.2
            d = y + sin(a) * length * 0.2
            path([(x, y), (b, d)], shade("332d43", n(0, 5)), w)
            path(
                [(x, y - w * 0.36), (b, d - w * 0.36)],
                shade("967256", n(0, 15)),
                w * 0.14,
            )
            w *= 0.92
            x, y = b, d
            if k and j in (2, 4):
                fork(
                    x,
                    y,
                    a + (-1 if j == 2 else 1) * u(0.15, 0.75),
                    length * u(0.53, 0.86),
                    w * 0.73,
                    k - 1,
                )
        if k == 0:
            tips.append((x, y))

    for q in [
        (1230, 512, -2.18, 228, 23, 6),
        (1213, 305, 3.48, 220, 17, 6),
        (-60, 211, -0.28, 229, 15, 5),
        (410, -38, 0.47, 169, 7, 5),
    ]:
        fork(*q)
    capture(BRANCH)
    for x, y in tips:
        if x < 0 or x > 1230 or y > 710 or y < -32:
            continue
        cluster(
            x,
            y,
            u(9, 44),
            choose(
                [
                    "aac64b 7a9939 7d9c41 c8cd55",
                    "e8d951 a7b342 ffe791 e9be43",
                    "597842 7b944b 2a634e 90a945",
                ]
            ),
            -0.22,
        )
    capture(LEAF)
    for i in range(39):
        x = n(719, 58)
        y = n(547, 19) - 0.22 * (x - 718)
        p.spray(x, y, n(0, 1), ["fa7870", "d5463f", "f0986c", "b54246", "ea5d40"])
    capture(BLOOM)
    if season is not None:
        season.accents(p.canvas, surfaces)
    return finish_bank(seed, surfaces)


def finish_bank(seed, surfaces):
    # Brushwork has a separate seed so changing a bristle cannot move a branch.
    brush = np.random.default_rng([seed, 130])
    rand = brush.uniform
    normal = brush.normal
    base = p.canvas
    y, x = np.indices((H, W), dtype="f")

    def field(w, h):
        return cv.resize(
            brush.standard_normal((h, w), dtype="f"),
            (W, H),
            interpolation=cv.INTER_CUBIC,
        )

    def soft(a, s):
        return cv.GaussianBlur(a, (0, 0), s)

    def mix(a, b, alpha):
        return a + (b - a) * alpha[..., None]

    # A distance wash keeps gaps in the canopy quiet, with a few sharp edges
    # where a twig, a flower or the serrations of a fern meet dry paper.
    wet = field(15, 10) * 0.28 + field(58, 40) * 0.16 + field(208, 131) * 0.08
    paper = field(1070, 710)
    tooth = field(W, H)
    edges = field(320, 221)
    wash = soft(base, 7).astype("f")
    # Each table starts with the background, then follows the layer order above.
    diffusion = np.array([0.71, 0.27, 0.54, 0.24, 0.22, 0.28, 0.13], "f")[surfaces]
    diffusion = np.clip(soft(diffusion, 6) + wet * 0.47, 0.03, 0.96)
    ground = mix(soft(base, 1.16).astype("f"), wash, diffusion)
    del wash, diffusion
    marks = byte(ground)

    # Distance and pressure vary together within each loaded stroke.
    def drag(i, j, length, width, angle, tint, bend, split):
        dx, dy = math.cos(angle), math.sin(angle)
        points = []
        for t, v in (
            (-0.54, -0.15),
            (-0.32, -0.89),
            (0.09, -0.96),
            (0.44, -0.55),
            (0.55, 0.08),
            (0.21, 0.66),
            (-0.25, 0.9),
            (-0.48, 0.65),
        ):
            a = length * (t + normal(0, 0.042))
            b = width * (v + normal(0, 0.15) + bend * (4 * t * t - 0.45))
            points.append((round(i + a * dx - b * dy), round(j + a * dy + b * dx)))
        cv.fillPoly(marks, [np.array(points, np.int32)], tint, cv.LINE_AA)
        if split:
            for _ in range(3):
                offset = width * rand(-1.3, 1.3)
                line = []
                for t in (rand(-0.7, -0.25), 0.0, rand(0.28, 0.76)):
                    b = offset + width * bend * (4 * t * t - 0.45)
                    line.append(
                        (
                            round(i + length * t * dx - b * dy),
                            round(j + length * t * dy + b * dx),
                        )
                    )
                cv.polylines(
                    marks,
                    [np.array(line, np.int32)],
                    False,
                    shade(tint, normal(0, 16), normal(0, 7)),
                    1,
                    cv.LINE_AA,
                )

    # Length, half width, angle and tilt spread in screen pixels and radians.
    gestures = [
        (66, 16, 1.34, 0.41),
        (107, 5, 1.54, 0.045),
        (48, 10, -0.12, 0.25),
        (9, 1, 0.12, 0.78),
        (12, 2, 0.05, 0.29),
        (16, 5, 0.05, 0.72),
        (7, 2, -0.25, 1.1),
    ]
    inclination = field(21, 14)
    for scale, count in ((1.5, 7200), (0.55, 17000)):
        for i, j in brush.integers([0, 0], [W, H], (count, 2)):
            kind = surfaces[j, i]
            if kind in (FERN, BRANCH) or wet[j, i] > 0.27:
                continue
            length, width, tilt, spread = gestures[kind]
            size = scale * math.exp(normal(-0.1, 0.48))
            a = tilt + spread * (inclination[j, i] * 0.86 + normal(0, 0.54))
            color = shade(ground[j, i], normal(0, 12), normal(0, 9))
            drag(
                int(i),
                int(j),
                min(length * size, 194),
                width * size * rand(0.45, 1.38),
                a,
                color,
                normal(0, 0.37),
                rand() < 0.26,
            )
    # Pigment collects at the edge of the damp patches. The tooth breaks
    # dry strokes into islands of colour without covering the whole sheet.
    dx = field(130, 100) * 2.5 + field(440, 340) * 1.48 + paper * 0.78
    dy = field(120, 86) * 2.9 + edges * 1.5 + field(1012, 670) * 0.95
    pigment = cv.remap(
        marks, x + dx, y + dy, cv.INTER_LINEAR, borderMode=cv.BORDER_REFLECT
    ).astype("f")
    strength = np.array([0.48, 0.68, 0.62, 0.08, 0.12, 0.4, 0.18], "f")[surfaces]
    colour = mix(
        ground,
        pigment,
        np.clip(
            soft(strength, 3) - wet * 0.26 + paper * 0.11 + tooth * 0.08, 0.02, 0.88
        ),
    )
    del pigment, strength
    light = cv.cvtColor(ground, cv.COLOR_RGB2GRAY)
    rim = (
        np.maximum(soft(light, 4) - light, 0) * 0.19
        + np.exp(-(((wet + 0.13) * 26) ** 2)) * 4
    )
    colour += ((field(43, 27) * 4 + edges * 2.4 + paper * 2 + tooth * 2.3) - rim)[
        ..., None
    ]
    colour += field(28, 16)[..., None] * np.array([6, 1, -6], "f")
    colour += field(61, 45)[..., None] * np.array([-2, -1, 5], "f")
    flow = soft(np.array([0.7, 0.30, 0.72, 0.33, 0.24, 0.51, 0.34], "f")[surfaces], 5)
    out = byte(
        cv.remap(
            colour,
            x + (dx + field(47, 24) * 1.55) * flow,
            y + (dy + field(57, 22) * 1.8) * flow,
            cv.INTER_LINEAR,
            borderMode=cv.BORDER_REFLECT,
        )
    )

    # Skip a lightly loaded brush across the grain after the wash has dried.
    del colour, flow, dx, dy
    marks = out.copy()
    for kind, count in ((TRUNK, 1650), (STONE, 1700), (LEAF, 2200), (BLOOM, 170)):
        ys, xs = np.where(surfaces == kind)
        if not len(xs):
            continue
        for sample in brush.integers(0, len(xs), count):
            i, j = int(xs[sample]), int(ys[sample])
            group = inclination[j, i]
            if wet[j, i] > 0.23 or group < -0.68:
                continue
            lightness = normal(0, 21)
            c = ground[j, i]
            if kind == TRUNK:
                length = rand(8, 59)
                width = rand(0.55, 4.2)
                angle = 1.575 + 0.07 * group + normal(0, 0.05)
                lightness += rand(-5, 16)
                if i > 450:
                    angle += 0.085
            elif kind == STONE:
                length = rand(5, 36)
                width = rand(1, 5)
                angle = group * 0.26 + normal(-0.21, 0.18)
            else:
                angle = normal(group * 0.79, 0.54)
                length = rand(3, 20)
                width = rand(1, 5)
                lightness += 9
                if kind == BLOOM:
                    length *= 0.53
                    width *= 0.6
                    lightness += 15
            drag(
                i,
                j,
                length,
                width,
                angle,
                shade(c, lightness, normal(0, 12)),
                normal(0, 0.45),
                rand() < 0.12,
            )
    # The outermost sprays are painted with the tip of the brush. A loaded
    # tip leaves a pool at the base and pulls out to a point in the light.
    ys, xs = np.where((surfaces == LEAF) & (light > 145))
    if len(xs):
        for sample in brush.integers(0, len(xs), 280):
            i, j = int(xs[sample]), int(ys[sample])
            if wet[j, i] > 0.19 or inclination[j, i] < -0.1:
                continue
            angle = normal(0.15, 1.18)
            size = rand(6, 22)
            point = (i + int(cos(angle) * size), j + int(sin(angle) * size))
            c = ground[j, i]
            cv.line(marks, (i, j), point, shade(c, -61, 12), 1, cv.LINE_AA)
            for t in (-1.3, -0.67, 0, 0.67, 1.3):
                a = angle + t + normal(0, 0.15)
                distance = size * rand(0.6, 1.3) * (1 - 0.34 * abs(t))
                dx, dy = distance * cos(a), distance * sin(a)

                shape = [
                    (
                        point[0] + round(dx * s - dy * v),
                        point[1] + round(dy * s + dx * v),
                    )
                    for s, v in (
                        (0, 0),
                        (0.34, 0.19),
                        (0.7, 0.07),
                        (1, 0),
                        (0.55, -0.1),
                        (0.23, -0.18),
                    )
                ]
                cv.fillPoly(
                    marks,
                    [np.array(shape, np.int32)],
                    shade(c, normal(25, 20), rand(0, 31)),
                    cv.LINE_AA,
                )
    dry = cv.remap(
        marks,
        x + paper * 0.42,
        y + tooth * 0.41,
        cv.INTER_LINEAR,
        borderMode=cv.BORDER_REFLECT,
    )
    return byte(
        mix(out.astype("f"), dry, np.clip(0.62 + paper * 0.15 + edges * 0.1, 0.12, 0.9))
    )
