"""Writes `assets/clouds.sprites`: the shadows of clouds on the land (D112),
drawn over it a shade darker, their edges broken so they read as soft.

Python's standard library alone, run by hand: `python scripts/make_clouds.py`.
The same bytes every run; an edit to the art goes here, not in the file.
"""

import math
import pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "clouds.sprites"
WIDE, TALL = 176, 84
# Ordered dithering: the share of the edge that is shaded.
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
# Each cloud's lobes: their middle and half their width and height.
CLOUDS = [
    [(58, 46, 44, 24), (98, 34, 40, 26), (130, 50, 34, 20), (84, 58, 42, 18)],
    [(44, 36, 34, 20), (80, 50, 38, 22), (116, 40, 36, 24), (146, 52, 22, 14)],
]


def cloud(lobes, most=16):
    """One cloud, no more than `most` sixteenths of any part of it shaded."""
    rows = []
    for y in range(TALL):
        row = ""
        for x in range(WIDE):
            deep = max(1 - math.hypot((x - cx) / rx, (y - cy) / ry) for cx, cy, rx, ry in lobes)
            deep += 0.035 * math.sin(x * 0.31 + y * 0.2) + 0.03 * math.sin(x * 0.13 - y * 0.41)
            row += "k" if min(deep * 5, most / 16) > (BAYER[y % 4][x % 4] + 0.5) / 16 else "."
        rows.append(row)
    return rows


def main():
    frames = "\n\n".join("\n".join(cloud(lobes, most)) for most in (16, 9, 4) for lobes in CLOUDS)
    head = "# The shadows of clouds (D112): two, whole and then thinner twice, as they come\n# and go with the day. Written by `scripts/make_clouds.py`.\n"
    OUT.write_text(f"{head}\nsprite cloud_shadow\norigin {WIDE // 2} {TALL // 2}\n{frames}\n", newline="\n")


if __name__ == "__main__":
    main()
