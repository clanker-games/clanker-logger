"""Writes assets/seasons.sprites, the trees' sprites for the seasons (D96):
Python's standard library alone, run by hand from the game's folder,
`python scripts/make_seasons.py`, and no part of the build. Run again, it
writes the same bytes.

Each is a copy of a sprite of assets/world.sprites, every frame of it, the
wind's lean frames among them, with its palette keys swapped before the
engine shades and outlines it, so the shading follows the new ramp:

- `pine_winter` and `pine_young_winter`: snow, cream, on every pixel of the
  crown with nothing above it, the top of each tier.
- `maple_spring`: the crown a shade fresher.
- `maple_fall` and `maple_young_fall`: the crown red, or in the light tone
  (frames 4 to 7 of each 8) gold.
- `maple_winter` and `maple_young_winter`: the crown bare wood, brown, with
  snow on its top. A stand-in until bare maples are drawn by hand.

The giant oaks keep their leaves all year.
"""

import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORLD = ROOT / "assets" / "world.sprites"
OUT = ROOT / "assets" / "seasons.sprites"

CROWN = {"pine": "efg", "maple": "bcd"}
SNOW = "w"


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


def pine_winter(frames, _):
    return [snow(f, CROWN["pine"]) for f in frames]


def maple_spring(frames, _):
    return [swap(f, {"b": "c", "c": "d"} if not light_tone(i) else {"c": "d"}) for i, f in enumerate(frames)]


def maple_fall(frames, young):
    out = []
    for i, f in enumerate(frames):
        gold = light_tone(i) and not young
        out.append(swap(f, {"c": "F", "d": "E", "b": "F"} if gold else {"b": "u", "c": "v", "d": "x"}))
    return out


def maple_winter(frames, _):
    return [snow(swap(f, {"b": "h", "c": "i", "d": "j"}), "hij") for f in frames]


MADE = [
    ("pine", "pine_winter", pine_winter, "the pine under snow"),
    ("pine_young", "pine_young_winter", pine_winter, "a young pine under snow"),
    ("maple", "maple_spring", maple_spring, "the maple in spring's fresh leaf"),
    ("maple", "maple_fall", maple_fall, "the maple turned, red, and gold in its light tone"),
    ("maple_young", "maple_young_fall", maple_fall, "a young maple turned red"),
    ("maple", "maple_winter", maple_winter, "the maple bare, snow on its top"),
    ("maple_young", "maple_young_winter", maple_winter, "a young maple bare, snow on its top"),
]


def main():
    lines = WORLD.read_text().split("\n")
    out = [
        "# The trees through the year (D96), written by scripts/make_seasons.py from",
        "# assets/world.sprites: edit those and run it again, never this file.",
    ]
    for source, name, make, about in MADE:
        head, frames = read(lines, source)
        made = make(frames, source.endswith("_young"))
        out += ["", f"# {about[0].upper()}{about[1:]}.", f"sprite {name}"] + head
        for i, frame in enumerate(made):
            if i:
                out.append("")
            out += frame
    OUT.write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
