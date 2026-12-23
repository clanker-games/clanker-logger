"""Writes assets/snow.sprites, the buildings and the town's things with snow on
them for winter (D112): Python's standard library alone, run by hand from the
game's folder, `python scripts/make_snow.py`, and no part of the build. Run
again, it writes the same bytes.

Each is a copy of a sprite of another file, every frame of it, its name with
`_snow` after it, which `seasons::snowed` gives in winter:

- a building with a roof: a blanket from the ridge down, its lower edge ragged,
  the courses of shingles showing through as its shade, a rim left along the
  eaves and here and there an icicle under them;
- anything else: a line of snow on each pixel with nothing over it.

A chimney and a belfry keep out of the blanket, with snow on their tops.
"""

import pathlib

from make_seasons import read

ROOT = pathlib.Path(__file__).resolve().parent.parent / "assets"
OUT = ROOT / "snow.sprites"

SNOW, SHADE = "w", "S"

# The roofs: a file, its sprite, the first and last row of the roof, how much of
# it the blanket covers, and the columns it keeps out of.
ROOFS = [
    ("world", "warehouse", 0, 24, 0.5, None),
    ("world", "workshop", 0, 9, 0.55, None),
    ("world", "barn", 0, 23, 0.5, None),
    ("world", "station", 0, 15, 0.55, None),
    ("world", "mill", 0, 12, 0.55, None),
    ("world", "cabin", 0, 15, 0.55, (29, 34)),
    ("world", "cabin_ruin", 14, 23, 0.4, None),
    ("world", "kiln_big", 6, 12, 0.6, (23, 30)),
    ("town", "farm", 0, 16, 0.55, None),
    ("town", "hardware", 0, 16, 0.55, None),
    ("town", "garage", 0, 16, 0.55, None),
    ("town", "goods", 0, 16, 0.55, None),
    ("town", "home", 3, 17, 0.55, (28, 32)),
    ("stage", "lane_home", 3, 17, 0.55, (28, 32)),
    ("shed", "saw_shed", 1, 11, 0.6, None),
]

# What only takes a line of snow along its tops.
TOPS = [
    ("world", "bridge_sign"),
    ("garden", "shrub"),
    ("garden", "bird_feeder"),
    ("town", "stool"),
    ("town", "chair"),
    ("town", "well"),
    ("town", "board"),
    ("town", "bench"),
    ("town", "lamp"),
    ("decor", "birdhouse_post"),
    ("decor", "signpost"),
    ("decor", "signpost_side"),
    ("decor", "mailbox"),
    ("decor", "mailbox_side"),
    ("decor", "picnic"),
    ("decor", "picnic_side"),
]


# What flowers in summer and stands dry in winter: a file, a sprite, and the
# rows of it that are its soil or its box, from the first.
DRY = [
    ("town", "roses", None),
    ("garden", "tulips", 10),
    ("garden", "daisies", 10),
    ("garden", "bluebells", 10),
    ("decor", "planter", 4),
    ("decor", "planter_side", 2),
]
# What the frost stops: the garden's water, frozen where it ran.
ICED = {
    "bird_bath": [
        ["..wwww..", "qwwwwwSq", "pSttSttp", ".pppppp.", "...qp...", "...qp...", "...qp...", "...qp...", "..qqpp..", ".wwpooo."],
    ],
    "fountain": [
        [
            "................",
            ".......w........",
            "......www.......",
            ".....tSqSt......",
            ".....tqqpS......",
            ".....SqppS......",
            ".....S.q.t......",
            "..wwwwwwwwwwwq..",
            ".qwwwwSppwwwwwp.",
            "qptSwwwSSwwwStpq",
            "qpSttSttSttStSpq",
            "qqwwpppppwwppwqq",
            ".qpwopppopwpopp.",
            ".qpoppopppoppop.",
            "..oppoppoppoppo.",
            "...oooooooooo...",
        ],
        [
            "................",
            ".......w........",
            "......www.......",
            ".....tSqSt......",
            ".....tqqpw......",
            ".....SqppS......",
            ".....w.q.t......",
            "..wwwwwwwwwwwq..",
            ".qwwwwSppwwwwwp.",
            "qptSwwwSSwwwStpq",
            "qpwttSttwttStSpq",
            "qqwwpppppwwppwqq",
            ".qpwopppopwpopp.",
            ".qpoppopppoppop.",
            "..oppoppoppoppo.",
            "...oooooooooo...",
        ],
    ],
}
PETALS, GREENS = "xvuEFtw", "abcdefgG"


def mixed(n):
    n = (n * 2654435761) & 0xFFFFFFFF
    n ^= n >> 15
    n = (n * 0x2C1B3C6D) & 0xFFFFFFFF
    return n ^ (n >> 13)


def wave(x, seed, size=6):
    """A smooth value in [0, 1) along x."""
    i, f = x // size, (x % size) / size
    f = f * f * (3 - 2 * f)
    a, b = (mixed(i + 91 * seed) % 997 / 997 for i in (i, i + 1))
    return a + (b - a) * f


def roof(frame, first, last, share, apart, seed):
    rows = [list(row) for row in frame]
    for x in range(len(frame[0])):
        column = [y for y in range(len(frame)) if frame[y][x] != "."]
        if not column:
            continue
        if apart and apart[0] <= x < apart[1]:
            rows[column[0]][x] = SNOW
            continue
        tops = [y for y in range(first, last + 1) if frame[y][x] != "."]
        if not tops:
            continue
        top = tops[0]
        deep = max(2, round((last - top) * share + (wave(x, seed) - 0.5) * 7))
        end = min(last - 2, top + deep)
        for y in range(top, end):
            # The shingles' courses show as a shade in the snow.
            course = y > top + 1 and frame[y][x] in "ouhk" and mixed(x // 3 + y * 31) % 3 == 0
            rows[y][x] = SHADE if course or y >= end - 1 - (mixed(x + seed) & 1) else SNOW
        # A rim along the eaves, and icicles.
        if mixed(x // 5 + seed * 7) % 4 != 0:
            rows[last][x] = SHADE if mixed(x + 3) % 4 == 0 else SNOW
            if last + 1 < len(rows) and mixed(x * 7 + seed) % 5 == 0 and frame[last + 1][x] != ".":
                rows[last + 1][x] = SHADE
                if last + 2 < len(rows) and mixed(x * 5 + seed) % 2 == 0:
                    rows[last + 2][x] = SHADE
    # The window boxes are under snow too.
    return ["".join(row).replace("xEdxEdx", "SwwSwwS").replace("xEdxEdx"[::-1], "SwwSwwS") for row in rows]


def roses(frame):
    """The rose bed under snow: bare canes through it, a hip left here and
    there."""
    rows = []
    for y, row in enumerate(frame):
        out = ""
        for x, key in enumerate(row):
            pick = mixed(x * 31 + y * 197) % 100
            if key in "cd":
                key = "w" if pick < 50 else "S" if pick < 72 else "i"
            elif key == "b":
                key = "i" if pick < 45 else "S"
            elif key in "xvu":
                key = "v" if key == "x" and pick < 70 else "h" if key == "u" else "S"
            elif key == "m" and pick < 60:
                key = "S"
            out += key
        rows.append(out)
    return rows


def dry(frame, soil):
    """A bed or a box of flowers in winter: the heads gone, the stalks dry and
    cut low, snow on the soil."""
    rows = []
    for y, row in enumerate(frame):
        out = ""
        for x, key in enumerate(row):
            pick = mixed(x * 31 + y * 197 + soil) % 100
            if soil == 2:
                # A box seen from its end: snow between its boards.
                key = "." if y < 2 else "w" if key in GREENS + "xwE" and pick < 60 else "S" if key in GREENS + "xwE" else key
            elif soil == 4:
                key = "." if y < 2 else ("w" if y == 2 else "S") if y < 4 else key
                if y == 2 and mixed(x * 7) % 4 == 0:
                    key = "."
            elif y < soil:
                key = "n" if key in GREENS and y >= soil - 5 and (y > soil - 3 or pick < 60) else "."
            elif y == soil:
                key = "w" if pick < 70 else "S"
            out += key
        rows.append(out)
    return rows


def tops(frame):
    rows = [list(row) for row in frame]
    for x in range(len(frame[0])):
        column = [y for y in range(len(frame)) if frame[y][x] != "."]
        if column:
            rows[column[0]][x] = SNOW
    return ["".join(row) for row in rows]


def main():
    text = {name: (ROOT / f"{name}.sprites").read_text().split("\n") for name in {each[0] for each in ROOFS + TOPS}}
    out = [
        "# The buildings and the town's things under winter's snow (D112), written by",
        "# scripts/make_snow.py from the other files: edit those and run it again,",
        "# never this file.",
    ]

    def write(name, head, frames):
        out.extend(["", f"sprite {name}_snow"] + head)
        for i, frame in enumerate(frames):
            if i:
                out.append("")
            out.extend(frame)

    for seed, (file, name, first, last, share, apart) in enumerate(ROOFS):
        head, frames = read(text[file], name)
        write(name, head, [roof(f, first, last, share, apart, seed * 5 + i) for i, f in enumerate(frames)])
    # The church, its nave's roof either side of the tower, once it stands.
    head, frames = read(text["stage"], "church")
    nave = roof(frames[-1], 14, 27, 0.55, (27, 45), 77)
    write("church", head, frames[:-1] + [nave])
    head, frames = read(text["stage"], "stage")
    write("stage", head, frames[:-1] + [tops(frames[-1])])
    for file, name in TOPS:
        head, frames = read(text[file], name)
        write(name, head, [tops(f) for f in frames])
    for file, name, soil in DRY:
        head, frames = read(text[file], name)
        write(name, head, [roses(f) if soil is None else dry(f, soil) for f in frames])
    for name, frames in ICED.items():
        write(name, read(text["garden"], name)[0], frames)
    OUT.write_text("\n".join(out) + "\n", newline="\n")


if __name__ == "__main__":
    main()
