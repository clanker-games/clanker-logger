"""Writes `assets/folk.sprites`, the townsfolk (D54), from one body in the
logger's frames: 8 by 14, its origin between the feet, frames 0 to 5 facing
down (two idle, four of the walk), 6 to 11 up, 12 to 17 right, flipped by the
game to face left, 18 sitting, facing down, and 19 and 20 a blink, facing down
and right. Each person is that body in
their own hair, skin, shirt and legs, with a head of their own style.

Python's standard library alone, run by hand: `python scripts/make_folk.py`.
The same bytes every run; an edit to the art goes here, not in the file.
"""

import pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "folk.sprites"

# Heads by style, each 8 wide and 6 tall, front, back and side. H is hair,
# S skin, k the eyes, M the mouth or beard.
HEADS = {
    "short": (
        ["..HHHH..", ".HHHHHH.", ".HSSSSH.", ".SkSSkS.", ".SSMMSS.", "..SSSS.."],
        ["..HHHH..", ".HHHHHH.", ".HHHHHH.", ".HHHHHH.", ".SHHHHS.", "..SSSS.."],
        ["..HHHH..", ".HHHHHH.", "..HSSSS.", "..HSSkS.", "..SSSMS.", "...SSS.."],
    ),
    "long": (
        ["..HHHH..", ".HHHHHH.", "HHSSSSHH", "HSkSSkSH", "HSSMMSSH", "H.SSSS.H"],
        ["..HHHH..", ".HHHHHH.", "HHHHHHHH", "HHHHHHHH", "HHHHHHHH", "H.HHHH.H"],
        ["..HHHH..", ".HHHHHH.", "HHHSSSS.", "HHHSSkS.", "HH.SSMS.", "H...SS.."],
    ),
    "bun": (
        ["...HH...", "..HHHH..", ".HSSSSH.", ".SkSSkS.", ".SSMMSS.", "..SSSS.."],
        ["...HH...", "..HHHH..", ".HHHHHH.", ".HHHHHH.", ".SHHHHS.", "..SSSS.."],
        ["..HH....", "..HHHH..", "..HSSSS.", "..HSSkS.", "..SSSMS.", "...SSS.."],
    ),
    "bald": (
        ["..SSSS..", ".HSSSSH.", ".HSSSSH.", ".SkSSkS.", ".SMMMMS.", "..MMMM.."],
        ["..SSSS..", ".SSSSSS.", ".HSSSSH.", ".HHHHHH.", ".SHHHHS.", "..SSSS.."],
        ["..SSSS..", ".SSSSSS.", "..HSSSS.", "..HSSkS.", "..SMMMS.", "...MMM.."],
    ),
    "hat": (
        ["..HHHH..", "HHHHHHHH", ".SSSSSS.", ".SkSSkS.", ".SMMMMS.", "..MMMM.."],
        ["..HHHH..", "HHHHHHHH", ".HHHHHH.", ".HHHHHH.", ".SHHHHS.", "..SSSS.."],
        ["..HHHH..", ".HHHHHHH", "..SSSSS.", "..SSSkS.", "..SMMMS.", "...MMM.."],
    ),
}

# The shirt's folds, V, are a collar at the neck and a hem at the waist: never
# two marks across the chest, which read as something else on a figure this
# small.
BODY = {
    "front": [".TTVVTT.", "TTTTTTTT", "TTTTTTTT", "SVVVVVVS", ".LLLLLL."],
    "back": [".TTTTTT.", "TTTTTTTT", "TTTTTTTT", "SVVVVVVS", ".LLLLLL."],
    # From the side the near arm hangs by the fold down the middle.
    "side": ["..TTTT..", "..TVTT..", "..TVTT..", "..TSTT..", "..LLLL.."],
    # Walking, the arms swing against the legs: one hand up ahead of the
    # body, the other down past the hem (D112).
    "front_left": [".TTVVTT.", "TTTTTTTT", "STTTTTTT", ".VVVVVVT", ".LLLLLLS"],
    "front_right": [".TTVVTT.", "TTTTTTTT", "TTTTTTTS", "TVVVVVV.", "SLLLLLL."],
    "back_left": [".TTTTTT.", "TTTTTTTT", "STTTTTTT", ".VVVVVVT", ".LLLLLLS"],
    "back_right": [".TTTTTT.", "TTTTTTTT", "TTTTTTTS", "TVVVVVV.", "SLLLLLL."],
    "side_fore": ["..TTTT..", "..TVTT..", "..TTVTT.", "..TTTTS.", "..LLLL.."],
    "side_aft": ["..TTTT..", "..TTVT..", ".TTVTT..", ".STTTT..", "..LLLL.."],
}

LEGS = {
    "stand": [".LL..LL.", ".LL..LL.", ".kk..kk."],
    "left": [".LL..LL.", ".kk..LL.", ".....kk."],
    "right": [".LL..LL.", ".LL..kk.", ".kk....."],
    "side_stand": ["...LL...", "...LL...", "...kkk.."],
    "side_stride": ["..L..L..", ".L....L.", "kk....kk"],
    "side_pass": ["...LL...", "...LL...", "..kkk..."],
    # Seated, from in front: knees toward the viewer, the feet below them.
    "sit": [".LLLLLL.", ".kk..kk."],
}

# Each person: their sprite's name, head style, and keys for hair, skin, the
# mouth or beard, shirt, the shirt's folds, and legs.
FOLK = [
    ("mabel", "bun", dict(H="q", S="z", M="z", T="v", V="u", L="v")),
    ("otto", "bald", dict(H="q", S="A", M="w", T="s", V="r", L="i")),
    ("june", "long", dict(H="E", S="A", M="z", T="g", V="f", L="s")),
    ("hank", "hat", dict(H="n", S="z", M="i", T="F", V="E", L="r")),
    ("rosa", "long", dict(H="h", S="y", M="y", T="t", V="s", L="u")),
    # Down the lane (D88): Nell in a farmer's red with a sunhat, Teo in a
    # carpenter's apron, short dark hair.
    ("nell", "hat", dict(H="E", S="z", M="z", T="x", V="v", L="s")),
    ("teo", "short", dict(H="h", S="y", M="y", T="n", V="m", L="r")),
]

# The shade under each skin.
SHADE = {"z": "y", "A": "z", "y": "i"}

POSES = []
for face, body in (("front", "front"), ("back", "back")):
    head = 0 if face == "front" else 1
    POSES += [
        ("stand", 11, body, 6, head, 0),
        ("stand", 11, body, 7, head, 1),
        ("left", 11, f"{body}_left", 6, head, 0),
        ("stand", 11, body, 7, head, 1),
        ("right", 11, f"{body}_right", 6, head, 0),
        ("stand", 11, body, 7, head, 1),
    ]
POSES += [
    ("side_stand", 11, "side", 6, 2, 0),
    ("side_stand", 11, "side", 7, 2, 1),
    ("side_stride", 11, "side_fore", 7, 2, 1),
    ("side_pass", 11, "side", 6, 2, 0),
    ("side_stride", 11, "side_aft", 7, 2, 1),
    ("side_pass", 11, "side", 6, 2, 0),
    ("sit", 11, "front", 6, 0, 0),
    # The eyes shut, for a blink: standing facing down, then right (D112).
    ("stand", 11, "front", 6, 3, 0),
    ("side_stand", 11, "side", 6, 4, 0),
]


def color(rows, keys):
    return ["".join(keys.get(ch, ch) for ch in row) for row in rows]


def person(name, style, keys):
    lines = [f"sprite {name}", "origin 4 14", "shade topleft", "outline ramp k", ""]
    heads = HEADS[style]
    for index, part in enumerate(("head_front", "head_back", "head_side")):
        lines += [f"part {part}"] + color(heads[index], keys) + [""]
    # Shut eyes are the skin a shade down its ramp.
    for index, part in ((0, "head_front_shut"), (2, "head_side_shut")):
        rows = [row.replace("k", SHADE[keys["S"]]) for row in color(heads[index], keys)]
        lines += [f"part {part}"] + rows + [""]
    for part, rows in BODY.items():
        lines += [f"part body_{part}"] + color(rows, keys) + [""]
    for part, rows in LEGS.items():
        lines += [f"part legs_{part}"] + color(rows, keys) + [""]
    heads = ("head_front", "head_back", "head_side", "head_front_shut", "head_side_shut")
    for legs, ly, body, by, head, hy in POSES:
        lines.append(f"pose legs_{legs} 0 {ly} body_{body} 0 {by} {heads[head]} 0 {hy}")
    return "\n".join(lines)


def main():
    head = (
        "# The townsfolk (D54), written by scripts/make_folk.py: edit that, not this.\n"
        "# Each is 8 by 14 before the outline, the origin between the feet, as the\n"
        "# logger: frames 0 to 5 face down (idle, idle, then a walk of four), 6 to 11\n"
        "# up, 12 to 17 right, flipped to face left, 18 sits, facing down, and 19 and\n"
        "# 20 blink, facing down and right (D112).\n"
        "# Mabel, Otto, June, Hank and Rosa.\n"
    )
    text = head + "\n" + "\n\n".join(person(*f) for f in FOLK) + "\n"
    OUT.write_bytes(text.encode("utf-8"))


if __name__ == "__main__":
    main()
