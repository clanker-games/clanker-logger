"""Writes assets/falling.sprites, the trees as they come down toward the viewer
(D112): Python's standard library alone, run by hand from the game's folder,
`python scripts/make_falling.py`, after `make_trees.py`, `make_giant.py` and
`make_seasons.py`, and no part of the build. Run again, it writes the same
bytes.

A tree falling right or left is its own sprite turned, and one falling up its own
stretched away. One falling down the screen passes over the logger's side of its
stump, crown last, so it is drawn the other way up: each tree's hand-drawn looks
mirrored top to bottom, the foot of the trunk at the origin, `NAME_down`, lit
from the top left again by the engine.
"""

import pathlib

from make_seasons import read

ROOT = pathlib.Path(__file__).resolve().parent.parent / "assets"
OUT = ROOT / "falling.sprites"

# A file, its sprite, how many of its first frames are looks, and its middle.
TREES = [
    ("world", "pine", 8, 8),
    ("world", "maple", 8, 8),
    ("giants", "giant_oak", 4, 18),
    ("seasons", "pine_winter", 8, 8),
    ("seasons", "maple_winter", 8, 8),
    ("seasons", "maple_spring", 8, 8),
    ("seasons", "maple_fall", 8, 8),
    ("seasons", "giant_oak_winter", 4, 18),
    ("seasons", "giant_oak_spring", 4, 18),
    ("seasons", "giant_oak_fall", 4, 18),
]


def main():
    out = [
        "# The trees coming down toward the viewer (D112), written by",
        "# scripts/make_falling.py from the trees' own sprites: edit those and run it",
        "# again, never this file.",
    ]
    for file, name, looks, middle in TREES:
        head, frames = read((ROOT / f"{file}.sprites").read_text().split("\n"), name)
        head = [f"origin {middle} 0"] + [line for line in head if not line.startswith("origin")]
        out += ["", f"sprite {name}_down"] + head
        for i, frame in enumerate(frames[:looks]):
            if i:
                out.append("")
            out += frame[::-1]
    OUT.write_text("\n".join(out) + "\n", newline="\n")


if __name__ == "__main__":
    main()
