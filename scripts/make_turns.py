"""Writes `assets/turns.sprites`: the truck and the tractor halfway through a
turn (D112), seen from a corner, for the few steps between one facing and the
next. Each is a small model of boxes and wheels, in the colors and the measures
of `truck.sprites` and `tractor.sprites`, turned an eighth of a round and drawn
as those are, from above and in front, lit from the top left.

Frame 0 comes toward the viewer and to the right, frame 1 goes away and to the
right; the game flips them for the left. The truck's next two are the same with
logs on its bed, and so the truck's small trailer; the tractor's next six with something on its front, on its
back, and on both.

Python's standard library alone, run by hand: `python scripts/make_turns.py`.
The same bytes every run; an edit to the art goes here, not in the file.
"""

import pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "turns.sprites"

# A material: its top, its face to the left and its face to the right.
RED = "xvu"
WOOD = "jih"
GLASS = "tts"
STEEL = "qpo"
TIRE = "okk"
YELLOW = "EEF"
BARK = "jih"
CUT = "AzA"
LAMP = "FEE"
# How much of the ground's depth shows, as the front and back views have it.
DEEP = 0.5


def box(model, u, v, z, material):
    """A box from the first to the last of each: along the way it faces, across
    it to its left, and up."""
    for a in range(u[0], u[1]):
        for b in range(v[0], v[1]):
            for c in range(z[0], z[1]):
                model[(a, b, c)] = material


def wheel(model, middle, radius, v, hub="p"):
    for a in range(-radius, radius + 1):
        for c in range(0, 2 * radius + 1):
            far = a * a + (c - radius) ** 2
            if far <= radius * radius + 1:
                for b in range(*v):
                    model[(middle + a, b, c)] = hub * 3 if far <= 1 else TIRE


def truck(logs):
    model = {}
    box(model, (-13, 13), (-5, 5), (3, 5), STEEL)
    for middle in (-10, 7):
        for v in ((-6, -4), (4, 6)):
            wheel(model, middle, 2, v)
    # The bed, its floor and its sides, then the cab over its windows, the hood.
    box(model, (-14, 2), (-6, 6), (4, 6), WOOD)
    for v in ((-6, -5), (5, 6)):
        box(model, (-14, 2), v, (6, 9), WOOD)
    box(model, (-14, -13), (-6, 6), (6, 9), WOOD)
    box(model, (2, 9), (-6, 6), (4, 9), RED)
    box(model, (2, 8), (-5, 5), (9, 12), GLASS)
    box(model, (2, 8), (-5, 5), (12, 13), RED)
    for u, v in ((2, -5), (2, 4), (7, -5), (7, 4)):
        box(model, (u, u + 1), (v, v + 1), (9, 12), RED)
    box(model, (9, 14), (-6, 6), (4, 8), RED)
    box(model, (13, 14), (-6, -4), (5, 7), LAMP)
    box(model, (13, 14), (4, 6), (5, 7), LAMP)
    box(model, (13, 14), (-3, 3), (4, 6), STEEL)
    if logs:
        for v, z in ((-5, 6), (-1, 6), (2, 6), (-3, 9), (1, 9)):
            box(model, (-13, 1), (v, v + 3), (z, z + 3), BARK)
            box(model, (-13, -12), (v, v + 3), (z, z + 3), CUT)
    return model


def trailer(logs):
    model = {}
    box(model, (-8, 8), (-5, 5), (3, 4), STEEL)
    for v in ((-6, -4), (4, 6)):
        wheel(model, 0, 2, v)
    box(model, (-8, 8), (-6, 6), (4, 5), WOOD)
    for v in ((-6, -5), (5, 6)):
        box(model, (-8, 8), v, (4, 8), WOOD)
    for u in ((-8, -7), (7, 8)):
        box(model, u, (-6, 6), (4, 8), WOOD)
    if logs:
        for v, z in ((-5, 5), (-1, 5), (2, 5), (-3, 8), (1, 8)):
            box(model, (-7, 7), (v, v + 3), (z, z + 3), BARK)
            for u in ((-7, -6), (6, 7)):
                box(model, u, (v, v + 3), (z, z + 3), CUT)
    return model


def tractor(front, back):
    model = {}
    box(model, (-9, 9), (-3, 3), (3, 6), STEEL)
    for v in ((-7, -4), (4, 7)):
        wheel(model, -8, 4, v)
        wheel(model, 6, 2, (v[0] + (v[0] < 0), v[1] - (v[0] > 0)))
    box(model, (-12, -3), (-4, 4), (6, 9), YELLOW)
    box(model, (-3, 11), (-4, 4), (5, 9), YELLOW)
    for u in (0, 3, 6):
        for v in (-4, 3):
            box(model, (u, u + 1), (v, v + 1), (6, 8), "kkk")
    box(model, (10, 11), (-2, 2), (5, 8), "kkk")
    box(model, (-10, -3), (-4, 4), (9, 11), GLASS)
    box(model, (-10, -3), (-4, 4), (11, 12), "FFF")
    for u, v in ((-10, -4), (-10, 3), (-4, -4), (-4, 3)):
        box(model, (u, u + 1), (v, v + 1), (9, 11), "FFF")
    box(model, (5, 6), (-1, 0), (9, 12), STEEL)
    if front:
        box(model, (11, 15), (-3, 3), (2, 7), STEEL)
    if back:
        box(model, (-17, -12), (-3, 3), (2, 7), STEEL)
    return model


def picture(model, way):
    """`model` facing down and right with `way` 1, up and right with -1."""
    half = 0.70710678
    best = {}
    for (u, v, z), material in model.items():
        faces = []
        if (u, v, z + 1) not in model:
            faces.append((0, 1))
        # Its nose is the face to the right as it comes, its tail the one to the
        # left as it goes.
        near = (u + 1, v, z) if way > 0 else (u - 1, v, z)
        if near not in model:
            faces.append((2 if way > 0 else 1, 0))
        if (u, v - 1, z) not in model:
            faces.append((1 if way > 0 else 2, 0))
        if not faces:
            continue
        for du in (0.0, 0.5):
            for dv in (0.0, 0.5):
                a, b = u + 0.25 + du, v + 0.25 + dv
                # To its left is up and to the right as it comes; as it goes,
                # up and to the left.
                right = (a + b) * half if way > 0 else (a - b) * half
                down = (a - b) * half if way > 0 else (-a - b) * half
                for side, top in faces:
                    x = int(right // 1)
                    y = int((down * DEEP - z - (1 if top else 0)) // 1)
                    deep = down + z * 0.6 + top * 0.3
                    if (x, y) not in best or best[(x, y)][0] < deep:
                        best[(x, y)] = (deep, material[side])
    return best


def frames(models):
    pictures = [picture(model, way) for model in models for way in (1, -1)]
    left = min(x for each in pictures for x, _ in each)
    right = max(x for each in pictures for x, _ in each)
    top = min(y for each in pictures for _, y in each)
    foot = max(y for each in pictures for _, y in each)
    rows = [
        ["".join(each.get((x, y), (0, "."))[1] for x in range(left, right + 1)) for y in range(top, foot + 1)] for each in pictures
    ]
    return (-left, -top), rows


def sprite(name, models):
    origin, rows = frames(models)
    head = f"sprite {name}\norigin {origin[0]} {origin[1]}\noutline ramp k\n"
    return head + "\n\n".join("\n".join(each) for each in rows) + "\n"


def main():
    out = [
        "# The truck and the tractor in the middle of a turn (D112). Written by\n# `scripts/make_turns.py`; edit the models there.\n",
        sprite("truck_turn", [truck(False), truck(True)]),
        sprite("truck_trailer_turn", [trailer(False), trailer(True)]),
        sprite("tractor_turn", [tractor(front, back) for back in (False, True) for front in (False, True)]),
    ]
    OUT.write_text("\n".join(out), newline="\n")


if __name__ == "__main__":
    main()
