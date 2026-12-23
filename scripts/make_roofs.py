"""Weathers the roofs of the buildings in `assets/world.sprites` and
`assets/town.sprites` (D112), in place: courses of shingles laid seam to seam,
one here and there bleached by the sun and one mossy, and the wall's first row
under the eaves in their shade. Python's standard library alone, run by hand
from the game's folder, `python scripts/make_roofs.py`; run again, it writes the
same bytes. After it, `make_stage.py`, whose homes are the town's, and
`make_snow.py`, which lays the snow on all of them.
"""

from make_seasons import is_row, read
from make_snow import ROOFS, ROOT, mixed

# A roof's shingles, by its base key: the seams', the bleached ones' and moss.
ROOF = {"p": ("o", "q", "g"), "i": ("h", "j", "g"), "v": ("u", "x", None), "f": ("e", "g", None), "u": ("h", "v", None)}
# A wall's keys in the shade of the eaves.
SHADE = {"v": "u", "x": "u", "E": "F", "s": "r", "t": "r", "j": "h", "i": "h", "n": "m", "q": "o", "p": "o"}


def shingled(frame, first, last, apart, seed, old):
    rows = [list(row) for row in frame]
    wide = len(rows[0])
    inside = [y for y in range(first, last + 1)]
    kept = lambda x: apart and apart[0] <= x < apart[1]
    counts = {}
    for y in inside:
        for x in range(wide):
            if not kept(x):
                counts[rows[y][x]] = counts.get(rows[y][x], 0) + 1
    base = max(ROOF, key=lambda key: counts.get(key, 0))
    seam, light, moss = ROOF[base]
    # Back to plain shingles first, so a second run finds what the first did.
    for y in inside[1:]:
        for x in range(wide):
            if not kept(x) and rows[y][x] in (light, moss):
                rows[y][x] = base
    course = lambda y: sum(rows[y][x] == seam for x in range(wide)) > wide * 0.6
    y = inside[1]
    while y <= last:
        if course(y):
            y += 1
            continue
        end = y
        while end + 1 <= last and not course(end + 1):
            end += 1
        seams = [x for x in range(wide) if rows[y][x] == seam and not kept(x)]
        for x in seams:
            for at in range(y, end + 1):
                if rows[at][x] == base:
                    rows[at][x] = seam
        edges = [-1] + seams + [wide]
        for left, right in zip(edges, edges[1:]):
            if right - left < 4:
                continue
            roll = mixed(left * 13 + y * 131 + seed * 977) % 100
            for x in range(left + 1, right):
                if kept(x):
                    continue
                for at in range(y, end + 1):
                    if rows[at][x] != base:
                        continue
                    if roll < 16 and at < end:
                        rows[at][x] = light
                    elif roll < 34 and at == y and x < right - 2:
                        rows[at][x] = light
                    elif old and moss and roll > 93 and (at == end or mixed(x + at * 7) % 3 == 0):
                        rows[at][x] = moss
        y = end + 1
    wall = last + 1
    rows[wall] = [SHADE.get(key, key) for key in rows[wall]]
    return ["".join(row) for row in rows]


def main():
    for name in ("world", "town"):
        path = ROOT / f"{name}.sprites"
        lines = path.read_text().split("\n")
        for seed, (file, sprite, first, last, _, apart) in enumerate(ROOFS):
            if file != name or sprite in ("cabin_ruin", "kiln_big", "workshop"):
                continue
            at = lines.index(f"sprite {sprite}") + 1
            index = 0
            while at < len(lines) and not lines[at].startswith("sprite "):
                if not is_row(lines[at]):
                    at += 1
                    continue
                end = at
                while end < len(lines) and is_row(lines[end]):
                    end += 1
                if end - at > last:
                    old = sprite in ("station", "mill", "cabin", "warehouse") or (sprite == "home" and index == 3)
                    lines[at:end] = shingled(lines[at:end], first, last, apart, seed + 31 * index, old)
                    index += 1
                at = end
        path.write_text("\n".join(lines), newline="\n")


if __name__ == "__main__":
    main()
