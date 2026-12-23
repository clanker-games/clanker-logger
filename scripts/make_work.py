"""Writes `assets/work.sprites`: the logger at work (D112). `logger_work` is
their body through a stroke, its sleeves with it, and `axe`, `bow_saw`
and `chainsaw` are what they hold, with their hands on it; `axe_sweep` is the
blur behind the axe on its way, pose 2, a frame a facing.

Six poses a facing, down, up and right, the game flipping the right-facing ones
to face left: 0 raising the axe, 1 the axe at its height, 2 on its way, 3 struck
home, 4 holding a saw, 5 the saw pushed on. The axe has the first four a facing,
each saw the last two.

Every frame is 34 by 30 with its origin at 16, 23 between the feet, so the
logger's own 8 by 14 is at 12 to 19 across and 9 to 22 down. All are drawn over
one another at the logger's feet.

Python's standard library alone, run by hand: `python scripts/make_work.py`.
The same bytes every run; an edit to the art goes here, not in the file.
"""

import pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "work.sprites"
WIDE, HIGH, LEFT, TOP = 34, 30, 12, 9

HEAD = {
    "down": ["..EEEE..", ".EEEEEE.", ".zzzzzz.", ".zkzzkz.", ".ziiiiz.", "..iiii.."],
    "up": ["..EEEE..", ".EEEEEE.", ".EEEEEE.", ".iiiiii.", ".iiiiii.", "..zzzz.."],
    "right": ["..EEEE..", ".EEEEEEE", "..zzzzz.", "..zzzkz.", "..iiizz.", "...iii.."],
}
# Straining: the eyes shut.
SHUT = {
    "down": ["..EEEE..", ".EEEEEE.", ".zzzzzz.", ".zjzzjz.", ".ziiiiz.", "..iiii.."],
    "up": HEAD["up"],
    "right": ["..EEEE..", ".EEEEEEE", "..zzzzz.", "..zzzjz.", "..iiizz.", "...iii.."],
}
TORSO = {
    "down": [".vvvvvv.", ".vuvvuv.", ".vvvvvv.", ".vvvvvv.", ".ssssss."],
    "up": [".vvvvvv.", ".vvvvvv.", ".vuvvuv.", ".vvvvvv.", ".ssssss."],
    "right": ["..vvvv..", "..vuvv..", "..vvvv..", "..vuvv..", "..ssss.."],
}
LEGS = {
    "down": [".ss..ss.", ".ss..ss.", ".kk..kk."],
    "up": [".ss..ss.", ".ss..ss.", ".kk..kk."],
    # Planted, a foot ahead and one behind.
    "right": ["..ssss..", ".ss..ss.", ".kk..kkk"],
}

# Each pose of the body: how far the head and the torso are from standing, over
# and down, whether the eyes are shut, and the sleeves' pixels, in the logger's
# own 8 by 14.
BODY = {
    "down": [
        ((0, 0), (0, 0), False, [(7, 7), (8, 6), (8, 5), (0, 7), (0, 8), (1, 8), (2, 8)]),
        ((0, 0), (0, -1), False, [(0, 6), (-1, 5), (-1, 4), (-1, 3), (0, 1), (-1, 2), (7, 6), (8, 5), (8, 4), (8, 3), (8, 2), (7, 1)]),
        ((0, 1), (0, 0), False, [(0, 7), (0, 8), (1, 8), (2, 8), (7, 7), (7, 8), (6, 8), (5, 8)]),
        ((0, 2), (0, 1), True, [(0, 8), (0, 9), (1, 10), (2, 11), (7, 8), (7, 9), (6, 10), (5, 11)]),
        ((0, 0), (0, 0), False, [(0, 7), (0, 8), (0, 9), (7, 7), (7, 8), (7, 9)]),
        ((0, 1), (0, 0), False, [(0, 7), (0, 8), (0, 9), (1, 10), (7, 7), (7, 8), (7, 9), (6, 10)]),
    ],
    "up": [
        ((0, 0), (0, 0), False, [(7, 7), (8, 6), (8, 5), (0, 7), (0, 8), (0, 9)]),
        ((0, 0), (0, -1), False, [(0, 6), (-1, 5), (-1, 4), (-1, 3), (-1, 2), (0, 1), (7, 6), (8, 5), (8, 4), (8, 3), (8, 2), (7, 1)]),
        ((0, 1), (0, 0), False, [(7, 7), (8, 7), (9, 6), (0, 7), (0, 8)]),
        ((0, 2), (0, 1), False, [(7, 8), (8, 7), (8, 6), (0, 8), (0, 9)]),
        ((0, 0), (0, 0), False, [(7, 7), (8, 7), (0, 7), (0, 8), (0, 9)]),
        ((0, 0), (0, 0), False, [(7, 7), (8, 6), (0, 7), (0, 8), (0, 9)]),
    ],
    "right": [
        ((0, 0), (0, 0), False, [(3, 7), (2, 7), (1, 7)]),
        ((0, 0), (0, 0), False, [(3, 6), (2, 6), (2, 5), (1, 4), (1, 3)]),
        ((1, 1), (0, 0), False, [(4, 7), (5, 7), (6, 6), (7, 6)]),
        ((2, 2), (1, 1), True, [(4, 8), (5, 8), (6, 9), (7, 9)]),
        ((1, 1), (0, 0), False, [(3, 7), (3, 8), (4, 9), (5, 9)]),
        ((2, 1), (1, 0), False, [(4, 7), (4, 8), (5, 9), (6, 9)]),
    ],
}

# The axe a facing and pose: pixels by key in the logger's own frame. z is a
# hand, j the handle, p and q the head, w what is left of its sweep.
AXE = {
    "down": [
        "z 7 6|z 8 4|j 8 3|j 9 2|j 9 1|j 9 0|j 10 -1|j 10 -2|p 9 -3|p 10 -3|p 11 -3|q 9 -4|q 10 -4|q 11 -4|q 12 -3",
        "z 3 0|z 4 -1|j 4 -2|j 4 -3|j 4 -4|p 3 -5|p 4 -5|p 5 -5|q 3 -6|q 4 -6|q 5 -6",
        "z 3 8|z 4 8|j 4 7|j 4 6|p 3 5|p 4 5|p 5 5|q 3 4|q 4 4|q 5 4|w 4 1|w 5 1|w 3 -1|w 4 -1|w 5 -1",
        "z 3 11|z 4 12|j 4 13|j 4 14|j 4 15|p 3 16|p 4 16|p 5 16|q 3 17|q 4 17|q 5 17",
    ],
    "up": [
        "z 8 4|z 9 5|j 9 3|j 9 2|j 9 1|j 10 0|j 10 -1|j 10 -2|p 9 -3|p 10 -3|p 11 -3|q 9 -4|q 10 -4|q 11 -4",
        "z 3 0|z 4 -1|j 4 -2|j 4 -3|j 4 -4|j 4 -5|p 3 -6|p 4 -6|p 5 -6|q 3 -7|q 4 -7|q 5 -7",
        "z 10 5|j 10 4|j 11 3|j 11 2|p 11 1|p 12 1|p 13 1|q 11 0|q 12 0|q 13 0|w 8 -4|w 9 -4|w 10 -3|w 11 -2",
        "z 8 5|j 8 4|j 8 3|j 7 2|j 7 1|p 5 0|p 6 0|p 7 0|q 5 -1|q 6 -1|q 7 -1",
    ],
    "right": [
        "z 1 8|z 0 6|j 0 5|j 0 4|j -1 3|j -1 2|j -2 1|j -2 0|q -4 -2|q -4 -1|p -3 -1|p -3 -2|p -2 -1|q -4 0",
        "z 1 2|z 0 1|j 0 0|j -1 -1|j -1 -2|j -2 -3|p -3 -4|p -2 -4|q -4 -4|q -4 -5|q -4 -3|p -3 -5",
        "z 8 5|j 9 4|j 9 3|j 10 2|j 10 1|p 11 0|p 10 0|q 12 0|q 12 1|q 12 -1|p 11 -1|w 9 -4|w 8 -5|w 7 -5|w 5 -6|w 4 -6|w 11 -3",
        "z 8 9|z 9 9|j 10 9|j 11 9|j 12 9|p 13 8|p 13 9|p 13 10|q 14 8|q 14 9|q 14 10|q 14 11",
    ],
}

# The saws, a facing: their hands with them, drawn for pose 4 and moved for
# pose 5 by SAW_PUSH.
BOW_SAW = {
    "down": "z 6 11|z 7 10|j 7 11|q 7 12|q 7 13|q 7 14|q 7 15|q 7 16|q 7 17|v 8 12|v 9 13|v 9 14|v 9 15|v 9 16|v 8 17",
    "up": "z 8 6|j 8 5|q 8 4|q 8 3|q 8 2|q 8 1|q 8 0|q 8 -1|v 9 4|v 10 3|v 10 2|v 10 1|v 10 0|v 9 -1",
    "right": "z 6 9|z 7 8|j 7 9|q 8 9|q 9 9|q 10 9|q 11 9|q 12 9|q 13 9|q 14 9|v 8 8|v 9 7|v 10 7|v 11 7|v 12 7|v 13 7|v 14 8",
}
CHAINSAW = {
    "down": "z 0 10|z 7 10|F 2 10|F 3 10|F 4 10|F 5 10|F 2 11|E 3 11|E 4 11|F 5 11|F 2 9|o 3 9|o 4 9|F 5 9|q 3 12|p 4 12|q 3 13|p 4 13|q 3 14|p 4 14|q 3 15|p 4 15|q 3 16|p 4 16",
    "up": "z 8 6|F 6 5|F 7 5|F 8 5|F 6 4|E 7 4|F 8 4|q 6 3|p 7 3|q 6 2|p 7 2|q 6 1|p 7 1|q 6 0|p 7 0|q 6 -1|p 7 -1|q 6 -2|p 7 -2",
    "right": "z 5 9|z 8 7|o 6 8|o 7 7|F 6 9|F 7 9|F 8 9|F 9 9|F 6 10|E 7 10|E 8 10|F 9 10|F 9 8|q 10 9|q 11 9|q 12 9|q 13 9|q 14 9|p 10 10|p 11 10|p 12 10|p 13 10|p 14 10",
}
SAW_PUSH = {"down": (0, 2), "up": (0, -2), "right": (2, 0)}
CHAINSAW_PUSH = {"down": (0, 1), "up": (0, -1), "right": (1, 0)}


def grid():
    return [["."] * WIDE for _ in range(HIGH)]


def put(art, x, y, key):
    art[TOP + y][LEFT + x] = key


def paste(art, rows, over, down):
    for y, row in enumerate(rows):
        for x, key in enumerate(row):
            if key != ".":
                put(art, x + over, y + down, key)


def body(facing, pose):
    (head_x, head_y), (torso_x, torso_y), shut, sleeves = BODY[facing][pose]
    art = grid()
    paste(art, LEGS[facing], 0, 11)
    paste(art, TORSO[facing], torso_x, 6 + torso_y)
    # A raised torso leaves no gap at the belt.
    if torso_y < 0:
        paste(art, TORSO[facing][4:], torso_x, 10)
    for x, y in sleeves:
        if facing == "up":
            put(art, x, y, "v")
    paste(art, (SHUT if shut else HEAD)[facing], head_x, head_y)
    for x, y in sleeves:
        if facing != "up":
            put(art, x, y, "v")
    # The near sleeve stands off the side-on torso by its fold.
    return art


def held(spec, over=(0, 0), sweep=False):
    """What is held, or with `sweep` the blur behind it, its pixels of w."""
    art = grid()
    for part in spec.split("|"):
        key, x, y = part.split()
        if (key == "w") != sweep:
            continue
        put(art, int(x) + over[0], int(y) + over[1], key)
    return art


def text(art):
    return "\n".join("".join(row) for row in art)


def sprite(name, lines, frames):
    return "\n".join([f"sprite {name}", "origin 16 23", *lines]) + "\n" + "\n\n".join(text(f) for f in frames) + "\n"


def main():
    ways = ["down", "up", "right"]
    out = [
        "# The logger at work and the tools in their hands (D112). Written by\n"
        "# `scripts/make_work.py`; edit the art there.\n",
        sprite("logger_work", ["shade topleft", "outline ramp k"], [body(way, pose) for way in ways for pose in range(6)]),
        sprite("axe", ["outline k"], [held(spec) for way in ways for spec in AXE[way]]),
        sprite("axe_sweep", [], [held(AXE[way][2], sweep=True) for way in ways]),
        sprite("bow_saw", ["outline k"], [held(BOW_SAW[way], by) for way in ways for by in ((0, 0), SAW_PUSH[way])]),
        sprite("chainsaw", ["outline k"], [held(CHAINSAW[way], by) for way in ways for by in ((0, 0), CHAINSAW_PUSH[way])]),
    ]
    OUT.write_text("\n".join(out), newline="\n")


if __name__ == "__main__":
    main()
