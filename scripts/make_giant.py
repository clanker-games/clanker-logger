"""Writes assets/giants.sprites, the giant oaks' art (D87): Python's standard
library alone, run by hand from the game's folder, `python scripts/make_giant.py`,
and no part of the build. Run again, it writes the same bytes.

A giant is drawn as clumps of leaves, each an oval laid over the ones before,
lit from the top left (`leaves.paint`, D112), so the crown reads as many clumps
and not one blob, on a thick grey-brown trunk with a flared root. Two shapes, a broad
round crown and a wider one of two lobes with its limbs showing, then the two
in the light tone, a shade up the grass ramp (D51), then the four leaning a
pixel left and a pixel right at the top (D71), as `make_sway.py` does for the
pine and the maple. The shadow, the stump of 2 by 2 tree cells, and the lying
log, 2 cells thick, follow.
"""

import pathlib

from leaves import paint

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "giants.sprites"

W, H = 36, 54
FOOT = (18, 53)
# Rows that lean in the wind, from the top.
MOST = 14

# The crown's clumps, (x, y, rx, ry), drawn in order: back ones first.
SHAPES = [
    # A broad round crown.
    [
        (18, 21, 17, 15),
        (8, 13, 7, 7), (28, 13, 7, 7), (18, 8, 9, 7), (13, 6, 5, 5), (24, 6, 5, 5),
        (5, 22, 5, 7), (31, 22, 5, 7), (4, 30, 4, 5), (32, 30, 4, 5),
        (12, 19, 7, 6), (24, 19, 7, 6), (18, 14, 6, 5),
        (9, 28, 7, 6), (27, 28, 7, 6), (18, 27, 8, 6),
        (13, 34, 7, 4), (23, 34, 7, 4),
    ],
    # A wider crown of two lobes, limbs showing between them.
    [
        (10, 20, 10, 13), (26, 18, 10, 13),
        (6, 12, 6, 6), (14, 8, 6, 6), (24, 6, 6, 6), (31, 12, 5, 6), (19, 12, 4, 4),
        (4, 22, 4, 6), (32, 22, 4, 7), (3, 30, 3, 4), (33, 29, 3, 4),
        (10, 17, 6, 5), (26, 15, 6, 5),
        (8, 27, 7, 6), (28, 26, 7, 6), (13, 33, 6, 4), (24, 32, 6, 4),
    ],
]

# The crown's keys, dark to light, the light tone a shade up (D51).
LEAF, LEAF_DARK, LEAF_LIGHT = "b", "a", "c"
LIGHT = {"a": "b", "b": "c", "c": "d"}
BARK, BARK_DARK = "i", "h"


def inside(x, y, clump):
    cx, cy, rx, ry = clump
    dx, dy = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
    return dx * dx + dy * dy


def crown(shape):
    grid = [["."] * W for _ in range(H)]
    for clump in shape:
        for y in range(H):
            for x in range(W):
                if inside(x, y, clump) <= 1.0:
                    grid[y][x] = LEAF
    # The first is the crown's body, behind the clumps.
    return paint(grid, LEAF, shape[1:], (LEAF_DARK, LEAF, LEAF_LIGHT), (18, 20), 0.016)


def trunk(grid, limbs):
    # The trunk, 10 wide, flaring to 14 at the root, from under the crown.
    for y in range(30, H):
        half = 5 if y < H - 4 else 5 + (y - (H - 5))
        for x in range(FOOT[0] - half, FOOT[0] + half):
            if grid[y][x] == "." or y > 36:
                # Bark in long plates, the cracks between them running down.
                fissure = x % 3 == (y // 9) % 3 and (y + x * 5) % 9 < 6
                grid[y][x] = BARK_DARK if fissure else BARK
    # Limbs between the lobes.
    if limbs:
        for i in range(9):
            for x, y in ((17 - i // 2, 30 - i), (19 + i // 2, 29 - i)):
                if grid[y][x] in (LEAF, LEAF_DARK, LEAF_LIGHT, "."):
                    grid[y][x] = BARK_DARK
    return grid


def rows(grid):
    return ["".join(row) for row in grid]


def light(frame):
    return ["".join(LIGHT.get(ch, ch) for ch in row) for row in frame]


def lean(frame, way):
    out = list(frame)
    for i, row in enumerate(out[:MOST]):
        if row[0] != "." or row[-1] != ".":
            break
        out[i] = row[1:] + "." if way < 0 else "." + row[:-1]
    return out


def sprite(name, origin, frames, comment, shaded=True):
    lines = [f"# {line}" for line in comment] + [f"sprite {name}", f"origin {origin[0]} {origin[1]}"]
    if shaded:
        lines += ["shade topleft", "outline ramp k"]
    for i, frame in enumerate(frames):
        if i:
            lines.append("")
        lines.extend(frame)
    return lines + [""]


def ellipse(w, h, ch="k"):
    out = []
    for y in range(h):
        row = ""
        for x in range(w):
            dx, dy = (x + 0.5 - w / 2) / (w / 2), (y + 0.5 - h / 2) / (h / 2)
            row += ch if dx * dx + dy * dy <= 1.0 else "."
        out.append(row)
    return out


def main():
    hand = [rows(trunk(crown(shape), i == 1)) for i, shape in enumerate(SHAPES)]
    hand = hand + [light(f) for f in hand]
    tree = hand + [lean(f, -1) for f in hand] + [lean(f, 1) for f in hand]
    out = [
        "# The giant oaks of the hills (D87), written by scripts/make_giant.py:",
        "# edit the script and run it again, not this file.",
        "",
    ]
    out += sprite("giant_oak", FOOT, tree, [
        f"A giant oak, {W} by {H}, its origin at the foot of its trunk, in the",
        "middle of the 2 by 2 cells it stands on: a broad round crown, frame 0, or",
        "a wider one of two lobes with its limbs showing, frame 1; frames 2 and 3",
        "are the two in the light tone (D51), 4 to 7 lean a pixel left at the top",
        "and 8 to 11 a pixel right (D71).",
    ])
    out += sprite("giant_oak_shadow", (12, 6), [ellipse(38, 12)], [
        "Under a giant: round its foot, reaching right past the crown.",
    ], shaded=False)
    stump = [
        "...nnnnnnnn...",
        ".nnAAAAAAAAnn.",
        "nnAAzzzzzzAAnn",
        "nAAzzAAAAzzAAn",
        "nAAzAAyyAAzAAn",
        "inAzzAAAAzzAni",
        "iinAAzzzzAAnii",
        "iiinnnnnnnniii",
        "iiiiiiiiiiiiii",
        "ihiiiihiiiihii",
        "iiiihiiiihiiii",
        "iiiiiiiiiiiiii",
    ]
    out += sprite("giant_oak_stump", (7, 11), [stump], [
        "A giant's stump, 14 by 12, its rings on top, left on its 2 by 2 cells.",
    ])
    out += sprite("giant_oak_stump_shadow", (6, 3), [ellipse(18, 6)], [
        "Under a giant's stump.",
    ], shaded=False)

    # The log, 14 thick: 2 cells less a pixel each side, as a pine's is 6.
    butt_across = ["kk", "nA", "AA", "Az", "zA", "Ay", "yA", "Ay", "yA", "Az", "zA", "AA", "nz", "kk"]
    # Furrows run along it, ending, stepping aside and starting again (D112).
    barks = [
        ["kk", "jj", "ji", "ii", "hh", "jj", "ij", "ii", "hh", "ii", "jj", "hh", "hh", "kk"],
        ["kk", "jj", "jj", "ii", "hi", "jh", "ii", "ii", "hh", "ji", "ij", "hh", "hh", "kk"],
        ["kk", "jj", "ij", "ii", "hh", "jj", "ii", "hi", "ih", "ii", "ji", "ih", "hh", "kk"],
    ]
    tip_across = [
        "....cb..",
        "...cbbb.",
        "kk.bbbab",
        "jjbbabbb",
        "iibbbbab",
        "iibabbbb",
        "iibbbbba",
        "iibbabbb",
        "iibbbbab",
        "iibabbbb",
        "iibbbbab",
        "hhbbabb.",
        "kk.bbab.",
        "...bab..",
        "....a...",
        "........",
    ]

    def turn(frame):
        # Across to down: the first column becomes the first row.
        return ["".join(frame[y][x] for y in range(len(frame))) for x in range(len(frame[0]))]

    out += [
        "# A giant's log lying on the ground, 2 cells thick, in pieces as a pine's:",
        "# the cut butt, bark in slices 2 long, three looks, and the crown's tip, 8",
        "# long. Each points right, its origin on the middle of its butt-side edge;",
        "# the _down pieces are the same turned to point down.",
        "",
    ]
    out += sprite("oak_log_butt_across", (0, 7), [butt_across], ["The cut butt."], shaded=False)
    out += sprite("oak_log_across", (0, 7), barks, ["Bark."], shaded=False)
    out += sprite("oak_log_tip_across", (0, 8), [tip_across], ["The crown's tip."], shaded=False)
    out += sprite("oak_log_butt_down", (7, 0), [turn(butt_across)], ["The butt, pointing down."], shaded=False)
    out += sprite("oak_log_down", (7, 0), [turn(f) for f in barks], ["Bark, pointing down."], shaded=False)
    out += sprite("oak_log_tip_down", (8, 0), [turn(tip_across)], ["The tip, pointing down."], shaded=False)
    OUT.write_text("\n".join(out), newline="\n")


if __name__ == "__main__":
    main()
