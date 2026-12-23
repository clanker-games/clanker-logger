"""Writes `assets/clouds.sprites`: the shadows of clouds on the land (D112),
drawn over it a shade darker, their edges broken so they read as soft, and the
mist that lies on the water of a morning.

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


# The mist's wisps: each a run of long lobes, over the water at the day's start.
MIST_WIDE, MIST_TALL = 96, 22
WISPS = [
    [(30, 13, 28, 5), (56, 9, 30, 6), (76, 14, 19, 4)],
    [(22, 8, 21, 4), (48, 13, 34, 6), (74, 8, 20, 5)],
]


def wisp(lobes, most):
    """One wisp of mist, no more than `most` sixteenths of any part of it there."""
    rows = []
    for y in range(MIST_TALL):
        row = ""
        for x in range(MIST_WIDE):
            deep = max(1 - math.hypot((x - cx) / rx, (y - cy) / ry) for cx, cy, rx, ry in lobes)
            deep += 0.06 * math.sin(x * 0.22 + y * 0.9)
            row += "S" if min(deep * 1.3, most / 16) > (BAYER[y % 4][x % 4] + 0.5) / 16 else "."
        rows.append(row)
    return rows


def main():
    frames = "\n\n".join("\n".join(cloud(lobes, most)) for most in (16, 9, 4) for lobes in CLOUDS)
    head = "# The shadows of clouds (D112): two, whole and then thinner twice, as they come\n# and go with the day. Written by `scripts/make_clouds.py`.\n"
    wisps = "\n\n".join("\n".join(wisp(lobes, most)) for most in (9, 5, 2) for lobes in WISPS)
    mist = f"# The mist on the water of a morning, two wisps, thinner twice.\nsprite mist\norigin {MIST_WIDE // 2} {MIST_TALL // 2}\n{wisps}\n"
    OUT.write_text(f"{head}\nsprite cloud_shadow\norigin {WIDE // 2} {TALL // 2}\n{frames}\n\n{mist}", newline="\n")


if __name__ == "__main__":
    main()
