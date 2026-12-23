"""How the big trees' crowns are painted (D112), for the scripts that write
them: clumps of leaves, each lit from the top left and shading those behind it,
and bare limbs with snow along them for winter. Python's standard library
alone; no script of its own.
"""

import math

SNOW = "w"


def speck(x, y, salt):
    """A number that jumps from pixel to pixel, so no line of leaves shows."""
    h = (x * 73856093 ^ y * 19349663 ^ salt * 83492791) & 0xFFFFFFFF
    h = ((h >> 13) ^ h) * 1274126177 & 0xFFFFFFFF
    return (h >> 16) & 0xFF


def paint(grid, keys, clumps, tone, middle, scale=0.03):
    """Paints the pixels of `grid`, a list of lists, whose key is in `keys`:
    `clumps` are ovals `(x, y, rx, ry)`, the ones in front last, `tone` the
    shade, middle and light keys, and `middle` the crown's own, away from which
    down and to the right less of each clump catches the light."""
    dark, mid, light = tone
    crown = {(x, y) for y, row in enumerate(grid) for x, c in enumerate(row) if c in keys}
    for x, y in crown:
        grid[y][x] = dark
    for index, (cx, cy, rx, ry) in enumerate(clumps):
        r = (rx + ry) / 2
        for x, y in crown:
            dx, dy = (x + 0.5 - cx) * r / rx, (y + 0.5 - cy) * r / ry
            # Leaves: a clump's edge goes in and out by a pixel.
            ragged = 0.9 if speck(x, y, index) < 90 else 0.0
            out = math.hypot(dx, dy) + ragged
            if out > r + 0.3:
                # Its own shade on those behind it, below and to the right.
                if out <= r + 1.2 and dx + dy > 0.5:
                    grid[y][x] = dark
                continue
            # Lit as a ball is, from a spot up and to its left: a round patch
            # of light, and a crescent of shade at its far side.
            spot = math.hypot(dx + r * 0.3, dy + r * 0.42) / r
            shaded = (cx - middle[0]) * scale + (cy - middle[1]) * scale
            # Leaves catch the light, or do not, a dab at a time.
            dab = speck(x // 2, y, index + 91)
            leaf = 0.16 if dab < 40 else -0.16 if dab > 216 else 0.0
            spot -= leaf
            grid[y][x] = light if spot < 0.5 - shaded else dark if spot > 1.14 - shaded * 0.6 else mid
    return grid


class Dice:
    """A small generator of its own, so every run draws the same tree."""

    def __init__(self, seed):
        self.state = seed

    def roll(self, low, high):
        self.state = (self.state * 1103515245 + 12345) % 2147483648
        return low + (high - low) * (self.state >> 8) / 8388608


def bare(width, height, within, start, seed, length, thick, bark, spread=0.55, up=0.35, deepest=5):
    """Bare limbs from `start`, the top of the trunk, as a grid: each limb
    `length` long and `thick` across forks into two or three shorter and
    thinner, never past `within`, the crown's pixels; `bark` the lit, middle
    and dark keys. Snow lies along what runs more across than up."""
    lit, middle, dark = bark
    grid = [["."] * width for _ in range(height)]
    dice = Dice(seed)
    wood = {}

    def limb(x, y, angle, length, thick, deep):
        steps = max(2, int(length))
        for _ in range(steps):
            x += math.cos(angle)
            y += math.sin(angle)
            # Limbs turn up toward the light as they go.
            angle += (-math.pi / 2 - angle) * 0.03 * up * 3 + dice.roll(-0.07, 0.07)
            px, py = int(x), int(y)
            if (px, py) not in within and (deep or not 0 <= py < height):
                return
            wide = max(1, round(thick))
            for i in range(wide):
                at = px - wide // 2 + i
                if 0 <= at < width:
                    key = middle if wide == 1 else lit if i == 0 else dark if i == wide - 1 else middle
                    if wide == 1 and deep > 3:
                        key = dark
                    if wood.get((at, py), 9) >= deep:
                        wood[(at, py)] = deep
                        grid[py][at] = key
            thick *= 0.985
        if deep >= deepest or length < 2.0:
            return
        forks = 3 if deep == 0 else 2
        for i in range(forks):
            turn = spread * ((i / (forks - 1)) * 2 - 1) + dice.roll(-0.16, 0.16)
            limb(x, y, angle + turn, length * dice.roll(0.78, 1.0), thick * 0.6, deep + 1)

    limb(start[0], start[1], -math.pi / 2, length, thick, 0)
    for x, y in sorted(wood):
        if y == 0 or (x, y - 1) in wood:
            continue
        if (x - 1, y) in wood or (x + 1, y) in wood or (x * 5 + y * 3) % 5 == 0:
            grid[y - 1][x] = SNOW
    return grid
