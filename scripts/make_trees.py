"""Paints the crowns of the pine and the maple in assets/world.sprites (D112):
Python's standard library alone, run by hand from the game's folder,
`python scripts/make_trees.py`, and no part of the build. Then run
`make_sway.py`, which writes the wind's lean frames from these, and
`make_seasons.py`, which writes the seasons' trees from those.

A tree's silhouette and trunk are drawn by hand, in rows, in its first four
frames, and stay as they are: what hides the logger, what a shadow lies under
and the look of the woods all come from the silhouette. This paints what is
inside it, light from the top left as everything is:

- a pine in tiers of boughs, each with the shade of the tier above at its top,
  its needles in strokes that fall outward and catch the light on the left;
- a maple in clumps of leaves, each a small ball lit on its own.

Frames 4 to 7 are the four again in the light tone, a shade up the ramp (D51).
Run again, it writes the same bytes, since it reads only the silhouettes.
"""

import pathlib

from leaves import paint

TOWN = pathlib.Path(__file__).resolve().parent.parent / "assets" / "town.sprites"
SPRITES = pathlib.Path(__file__).resolve().parent.parent / "assets" / "world.sprites"
SHAPES = 4

# Each ramp's keys that may lie in a crown, and its shade, middle and light.
CROWN = {"pine": "efgd", "maple": "bcdG"}
TONES = {
    "pine": ("efg", "fgd"),
    "maple": ("bcd", "cdG"),
}

# The maple's clumps of leaves by shape, each its middle and radius, the ones in
# front last.
CLUMPS = [
    [(11, 3, 3), (5, 3, 4), (14, 7, 3), (2, 8, 3), (8, 7, 4), (13, 12, 3), (3, 13, 3), (9, 12, 4), (6, 16, 3), (11, 17, 3)],
    [(9, 3, 3), (5, 6, 3), (11, 7, 3), (8, 9, 3), (4, 12, 3), (12, 13, 3), (8, 14, 4)],
    [(12, 4, 4), (4, 4, 4), (8, 7, 3), (13, 9, 3), (3, 9, 3), (10, 12, 4), (5, 13, 3), (8, 16, 2)],
    [(11, 5, 3), (6, 5, 4), (12, 9, 3), (4, 9, 3), (8, 11, 4)],
]


def is_row(line):
    return bool(line) and " " not in line and not line.startswith("#")


def span(row, keys):
    at = [x for x, c in enumerate(row) if c in keys]
    return (at[0], at[-1]) if at else None


def tiers(frame, keys):
    """For each row, its tier's first and last row: a tier ends where the crown
    draws in again by two pixels or more, or the trunk shows."""
    spans = [span(row, keys) for row in frame]
    out = [None] * len(frame)
    start = None
    for y, s in enumerate(spans):
        if s is None:
            start = None
            continue
        if start is None:
            start = y
        after = spans[y + 1] if y + 1 < len(spans) else None
        if after is None or (after[1] - after[0]) <= (s[1] - s[0]) - 2:
            for r in range(start, y + 1):
                out[r] = (start, y)
            start = None
    return out


def pine(frame, _, tone):
    dark, mid, light = tone
    keys = CROWN["pine"]
    rows = [list(row) for row in frame]
    tier = tiers(frame, keys)
    first = min(y for y, t in enumerate(tier) if t)
    for y, row in enumerate(frame):
        for x, c in enumerate(row):
            if c not in keys:
                continue
            top, foot = tier[y]
            left, right = span(row, keys)
            middle = (left + right) / 2
            half = max(1.0, (right - left) / 2)
            u = (x - middle) / half
            key = mid
            # Boughs: strokes that fall away from the trunk's line.
            fall = int(abs(x - middle) + 0.5)
            stroke = (y - top - fall // 2 + (0 if u < 0 else 1)) % 3
            if stroke == 1 and u < (0.15 if light != "d" else -0.35) and y > top:
                key = light
            elif stroke == 0 and u > 0.05 and y > first + 1:
                key = dark
            # The tier above lies in the light: its shade on this one's top.
            if top != first and y == top and u > -0.75:
                key = dark
            if top != first and y == top + 1 and u > 0.35:
                key = dark
            # The underside of the last boughs, away from the light.
            if y == foot and u > 0.3:
                key = dark
            rows[y][x] = key
    return ["".join(row) for row in rows]


def maple(frame, shape, tone):
    rows = [list(row) for row in frame]
    clumps = [(cx, cy, r, r) for cx, cy, r in CLUMPS[shape]]
    return ["".join(row) for row in paint(rows, CROWN["maple"], clumps, tone, (8, 9))]


# The square's old tree, its crown's clumps, back ones first.
OLD = [
    (24, 8, 8, 6), (15, 7, 7, 5), (34, 9, 7, 6), (8, 13, 6, 5), (41, 16, 5, 5), (22, 13, 7, 5), (31, 16, 7, 5),
    (13, 17, 7, 5), (5, 21, 5, 5), (43, 22, 5, 5), (22, 21, 7, 5), (35, 23, 7, 5), (12, 26, 7, 5), (27, 27, 8, 5),
    (41, 28, 5, 4), (18, 30, 6, 3), (34, 30, 6, 3), (8, 29, 4, 3),
]


def old_tree(lines):
    """The old tree's crown in `assets/town.sprites`, painted as the others."""
    start = lines.index("sprite old_tree")
    at = next(i for i in range(start + 1, len(lines)) if is_row(lines[i]))
    end = next(i for i in range(at, len(lines)) if not lines[i])
    rows = [list(line) for line in lines[at:end]]
    # Only the crown: its keys above the trunk.
    painted = paint(rows, "bcd", OLD, ("b", "c", "d"), (24, 17), 0.014)
    return lines[:at] + ["".join(row) for row in painted] + lines[end:]


PAINT = {"pine": pine, "maple": maple}


def rewrite(lines, name):
    start = lines.index(f"sprite {name}")
    at = start + 1
    while not is_row(lines[at]):
        at += 1
    frames, end = [[]], at
    while end < len(lines):
        line = lines[end]
        if is_row(line):
            frames[-1].append(line)
        elif not line and end + 1 < len(lines) and is_row(lines[end + 1]):
            frames.append([])
        else:
            break
        end += 1
    made = []
    for tone in TONES[name]:
        made += [PAINT[name](frames[shape], shape, tone) for shape in range(SHAPES)]
    out = made + frames[len(made):]
    body = []
    for i, frame in enumerate(out):
        if i:
            body.append("")
        body.extend(frame)
    return lines[:at] + body + lines[end:]


def main():
    lines = SPRITES.read_text().split("\n")
    for name in PAINT:
        lines = rewrite(lines, name)
    SPRITES.write_text("\n".join(lines), newline="\n")
    TOWN.write_text("\n".join(old_tree(TOWN.read_text().split("\n"))), newline="\n")


if __name__ == "__main__":
    main()
