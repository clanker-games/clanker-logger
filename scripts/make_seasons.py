"""Writes assets/seasons.sprites, the trees' sprites for the seasons (D96):
Python's standard library alone, run by hand from the game's folder,
`python scripts/make_seasons.py`, and no part of the build. Run again, it
writes the same bytes.

Each is a copy of a sprite of assets/world.sprites, every frame of it, the
wind's lean frames among them, with its palette keys swapped before the
engine shades and outlines it, so the shading follows the new ramp:

- `pine_winter` and `pine_young_winter`: snow, cream, on every pixel of the
  crown with nothing above it, the top of each tier, its shade under that, and
  some along the boughs that catch the light.
- `maple_spring`: the crown a shade fresher with red buds, or in the light tone
  in blossom (D112).
- `maple_fall` and `maple_young_fall`: the crown red, or in the light tone
  (frames 4 to 7 of each 8) gold.
- `maple_winter`: the maple bare (D112), its limbs and twigs drawn from
  `LIMBS`, a tree a shape, with snow lying along them; no outline, so the twigs
  stay thin against the snow.
- `maple_young_winter`: a young maple's crown brown, with snow on its top.

- `giant_oak_spring`, `_fall` and `_winter`, from assets/giants.sprites (D112):
  fresh green, russet, and bare but for the last dead leaves an oak holds.
- `old_tree_spring`, `_fall` and `_winter`, the town square's shade tree, from
  assets/town.sprites.
"""

import pathlib

from leaves import bare as limbs
from make_giant import MOST as GIANT_MOST
from make_sway import MOST, lean

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORLD = ROOT / "assets" / "world.sprites"
GIANTS = ROOT / "assets" / "giants.sprites"
TOWN = ROOT / "assets" / "town.sprites"
OUT = ROOT / "assets" / "seasons.sprites"

CROWN = {"pine": "efg", "maple": "bcd"}
SNOW = "w"
SNOW_SHADE = "S"


def is_row(line):
    return bool(line) and " " not in line and not line.startswith("#")


def read(lines, name):
    """The sprite's header lines (origin, shade, outline) and its frames."""
    start = lines.index(f"sprite {name}")
    at = start + 1
    head = []
    while not is_row(lines[at]):
        if lines[at].split() and lines[at].split()[0] in ("origin", "shade", "outline"):
            head.append(lines[at])
        at += 1
    frames = [[]]
    while at < len(lines):
        line = lines[at]
        if is_row(line):
            frames[-1].append(line)
        elif not line and at + 1 < len(lines) and is_row(lines[at + 1]):
            frames.append([])
        else:
            break
        at += 1
    return head, frames


def swap(frame, table):
    return ["".join(table.get(c, c) for c in row) for row in frame]


def snow(frame, crown):
    """Cream on each crown pixel with nothing above it."""
    rows = [list(row) for row in frame]
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c in crown and (y == 0 or frame[y - 1][x] == "."):
                rows[y][x] = SNOW
    return ["".join(row) for row in rows]


def light_tone(index):
    return index % 8 >= 4


def laden(frame, crown, light):
    """Snow lying on the boughs too: on half of the strokes that catch the
    light, and in shade under the cream of each tier's edge."""
    rows = [list(row) for row in snow(frame, crown)]
    for y, row in enumerate(frame):
        for x, c in enumerate(row):
            if c not in crown or rows[y][x] == SNOW:
                continue
            under = y > 0 and rows[y - 1][x] == SNOW and frame[y - 1][x] in crown
            if c in light and (x + y * 2) % 5 < 2:
                rows[y][x] = SNOW_SHADE if y % 2 else SNOW
            elif under and (x * 3 + y) % 4 != 0:
                rows[y][x] = SNOW_SHADE
    return ["".join(row) for row in rows]


def pine_winter(frames, _):
    crown = CROWN["pine"] + "d"
    return [laden(f, crown, "d" if light_tone(i) else "g") for i, f in enumerate(frames)]


# Spring's crowns: fresh green with red buds, and in the light tone in blossom.
FRESH = {"b": "c", "c": "d", "d": "G"}
BLOSSOM = {"b": "z", "c": "z", "d": "A", "G": "w"}


def dotted(frame, on, one_in, keys):
    """`frame` with a dot of one of `keys` on one in `one_in` of its `on` pixels."""
    rows = [list(row) for row in frame]
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            n = ((x * 73856093) ^ (y * 19349663) ^ (x * y * 83492791)) >> 4
            if c in on and n % one_in == 0:
                row[x] = keys[n // one_in % len(keys)]
    return ["".join(row) for row in rows]


def maple_spring(frames, _):
    hand = []
    for i, f in enumerate(frames[:8]):
        if light_tone(i):
            hand.append(dotted(swap(f, BLOSSOM), "zAw", 9, "wwx"))
        else:
            hand.append(dotted(swap(f, FRESH), "cdG", 31, "xA"))
    return hand + [lean(f, MOST["maple"], -1) for f in hand] + [lean(f, MOST["maple"], 1) for f in hand]


# Fall's crowns: red, and in the light tone gold or, every other shape, orange.
RED = {"b": "u", "c": "v", "d": "x"}
GOLD = {"b": "O", "c": "O", "d": "E", "G": "E"}
ORANGE = {"b": "v", "c": "v", "d": "O", "G": "E"}


def maple_fall(frames, young):
    out = []
    for i, f in enumerate(frames):
        light = light_tone(i) and not young
        out.append(swap(f, RED if not light else ORANGE if i % 2 else GOLD))
    return out


# The bare maples' limbs, a list a shape: each limb the points it runs through
# from the trunk out, and how far along it is two pixels thick.
LIMBS = [
    [
        ([(7, 20), (7, 12), (6, 7), (6, 2)], 9),
        ([(8, 18), (11, 13), (13, 8), (13, 4)], 5),
        ([(7, 19), (3, 14), (1, 9)], 5),
        ([(7, 12), (10, 8), (10, 2)], 2),
        ([(3, 14), (4, 10), (3, 5)], 0),
        ([(12, 11), (15, 9), (15, 7)], 0),
        ([(9, 16), (14, 14)], 0),
        ([(4, 15), (1, 14)], 0),
        ([(6, 7), (4, 4)], 0),
        ([(10, 8), (12, 5)], 0),
    ],
    [
        ([(7, 20), (8, 12), (7, 6), (8, 0)], 9),
        ([(8, 16), (11, 12), (12, 7)], 4),
        ([(7, 18), (4, 13), (3, 8)], 4),
        ([(8, 10), (10, 6), (10, 3)], 0),
        ([(7, 9), (5, 5), (5, 3)], 0),
        ([(4, 13), (2, 11)], 0),
        ([(11, 12), (13, 11)], 0),
        ([(9, 17), (12, 15)], 0),
    ],
    [
        ([(7, 18), (5, 12), (4, 6), (5, 0)], 7),
        ([(8, 18), (10, 12), (12, 6), (11, 1)], 7),
        ([(5, 12), (2, 9), (1, 4)], 2),
        ([(10, 12), (14, 9), (15, 4)], 2),
        ([(5, 9), (8, 5), (7, 2)], 0),
        ([(11, 8), (9, 4)], 0),
        ([(6, 14), (2, 13)], 0),
        ([(10, 14), (14, 13)], 0),
        ([(13, 9), (13, 4)], 0),
    ],
    [
        ([(7, 19), (7, 11), (8, 6), (7, 1)], 8),
        ([(8, 14), (11, 10), (14, 7)], 3),
        ([(7, 13), (4, 9), (3, 4)], 3),
        ([(8, 8), (11, 5), (11, 2)], 0),
        ([(4, 9), (1, 8)], 0),
        ([(11, 10), (13, 11)], 0),
        ([(6, 9), (5, 4)], 0),
    ],
]


def steps(points):
    """The pixels of a limb, end to end, one a step along its longer side."""
    out = []
    for (ax, ay), (bx, by) in zip(points, points[1:]):
        n = max(abs(bx - ax), abs(by - ay))
        for i in range(n + 1):
            at = (ax + round((bx - ax) * i / n), ay + round((by - ay) * i / n))
            if not out or out[-1] != at:
                out.append(at)
    return out


def bare(frame, shape, light):
    """The maple of `frame` with its crown off and its limbs bare."""
    limb, twig, lit = ("q", "p", "S") if light else ("p", "o", "q")
    rows = [["." if c in "bcdG" else c for c in row] for row in frame]
    wood = set()

    def put(x, y, key):
        if 0 <= x < len(rows[0]) and 0 <= y < len(rows):
            rows[y][x] = key
            wood.add((x, y))

    for points, thick in reversed(LIMBS[shape]):
        for i, (x, y) in enumerate(steps(points)):
            put(x, y, limb if i < thick else twig)
            if i < thick:
                put(x + 1, y, "o")
    # The trunk, lit on its left.
    for y, row in enumerate(frame):
        at = [x for x, c in enumerate(row) if c in "op"]
        if at and "b" not in row and "c" not in row and "d" not in row:
            for x in at:
                rows[y][x] = lit if x == at[0] else "o" if x == at[-1] else limb
    # Snow along the limbs, where they lie more across than up.
    for x, y in sorted(wood):
        above = (x, y - 1)
        if above in wood or y == 0 or rows[y - 1][x] != ".":
            continue
        if (x - 1, y) in wood or (x + 1, y) in wood or (x * 5 + y * 3) % 4 == 0:
            rows[y - 1][x] = SNOW
    return ["".join(row) for row in rows]


def maple_winter(frames, _):
    made = [bare(frames[i], i % 4, light_tone(i)) for i in range(8)]
    return made + [lean(f, MOST["maple"], -1) for f in made] + [lean(f, MOST["maple"], 1) for f in made]


def oak_spring(frames, _):
    return [swap(f, {"a": "b", "b": "c", "c": "d", "d": "G"}) for f in frames]


# An oak turns brown, late: russet, and in the light tone rust and gold.
RUSSET = {"a": "h", "b": "i", "c": "O"}
RUST = {"a": "i", "b": "i", "c": "O", "d": "E"}


def oak_fall(frames, _):
    return [swap(f, RUSSET if i % 4 < 2 else RUST) for i, f in enumerate(frames)]


def big_bare(frame, crown, foot, top, seed, length, thick, leaves):
    """A big tree bare: its trunk up to `top`, its limbs within its crown's
    outline, and on them a few dead leaves where `leaves` says."""
    within = {(x, y) for y, row in enumerate(frame) for x, c in enumerate(row) if c in crown or y < top and c != "."}
    within |= {(x, y) for y in range(top - 8, top + 3) for x in range(foot - 6, foot + 6)}
    grid = limbs(len(frame[0]), len(frame), within, (foot, top), seed, length, thick, ("j", "i", "h"), 0.8, 0.12)
    for y, row in enumerate(frame):
        for x, c in enumerate(row):
            if y >= top and c in "ihj" and grid[y][x] in "." + SNOW:
                grid[y][x] = c
            elif leaves and grid[y][x] == "." and (x, y) in within and y < top - 4:
                near = any(0 <= x + dx < len(row) and grid[y + dy][x + dx] in "ihj" for dx, dy in ((0, -1), (1, 0), (-1, 0)) if y + dy >= 0)
                if near and (x * 13 + y * 7) % 17 == 0:
                    grid[y][x] = "O" if (x + y) % 2 else "F"
    return ["".join(row) for row in grid]


def oak_winter(frames, _):
    made = [big_bare(frames[i], "abcd", 18, 38, (5, 22)[i % 2], 9.5, 9.0, True) for i in range(4)]
    made = made[:2] + [swap(f, {"j": "n", "i": "j", "h": "i"}) for f in made[2:]]
    return made + [lean(f, GIANT_MOST, -1) for f in made] + [lean(f, GIANT_MOST, 1) for f in made]


def old_spring(frames, _):
    return [dotted(swap(f, FRESH), "dG", 6, "wAw") for f in frames]


def old_fall(frames, _):
    return [swap(f, {"b": "v", "c": "O", "d": "E"}) for f in frames]


def old_winter(frames, _):
    return [big_bare(frames[0], "bcd", 24, 35, 9, 9.0, 7.0, False)]


def maple_young_winter(frames, _):
    return [snow(swap(f, {"b": "h", "c": "i", "d": "j"}), "hij") for f in frames]


MADE = [
    ("pine", "pine_winter", pine_winter, "the pine under snow"),
    ("pine_young", "pine_young_winter", pine_winter, "a young pine under snow"),
    ("maple", "maple_spring", maple_spring, "the maple in spring's fresh leaf"),
    ("maple", "maple_fall", maple_fall, "the maple turned, red, and gold in its light tone"),
    ("maple_young", "maple_young_fall", maple_fall, "a young maple turned red"),
    ("maple", "maple_winter", maple_winter, "the maple bare, snow along its limbs"),
    ("maple_young", "maple_young_winter", maple_young_winter, "a young maple bare, snow on its top"),
    ("giant_oak", "giant_oak_spring", oak_spring, "a giant oak in spring's fresh leaf"),
    ("giant_oak", "giant_oak_fall", oak_fall, "a giant oak turned russet, and rust in its light tone"),
    ("giant_oak", "giant_oak_winter", oak_winter, "a giant oak bare but for its last leaves, snow along its limbs"),
    ("old_tree", "old_tree_spring", old_spring, "the square's old tree in spring"),
    ("old_tree", "old_tree_fall", old_fall, "the square's old tree turned"),
    ("old_tree", "old_tree_winter", old_winter, "the square's old tree bare, snow along its limbs"),
]


def main():
    lines = [line for path in (WORLD, GIANTS, TOWN) for line in path.read_text().split("\n") + [""]]
    out = [
        "# The trees through the year (D96), written by scripts/make_seasons.py from",
        "# assets/world.sprites, giants.sprites and town.sprites: edit those and run it",
        "# again, never this file.",
    ]
    for source, name, make, about in MADE:
        head, frames = read(lines, source)
        made = make(frames, source.endswith("_young"))
        if make in (maple_winter, oak_winter, old_winter):
            head = [line for line in head if line.startswith("origin")]
        out += ["", f"# {about[0].upper()}{about[1:]}.", f"sprite {name}"] + head
        for i, frame in enumerate(made):
            if i:
                out.append("")
            out += frame
    OUT.write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
