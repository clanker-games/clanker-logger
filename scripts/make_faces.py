"""Writes `assets/faces.sprites`, the townsfolk's faces for the talk box
(D112): 36 by 36, a sprite each, frame 0 at rest, 1 the mouth open, 2 a blink.
Each is one head in its own skin, hair and clothes, lit from the top left, as
`make_folk.py` makes their figures from one body, in the same colors.

Python's standard library alone, run by hand: `python scripts/make_faces.py`.
The same bytes every run; an edit to the art goes here, not in the file.
"""

import pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "faces.sprites"

N = 36
# A skin's shade, itself, its light and its lips, by its key in `make_folk`.
SKINS = {"z": "yzAx", "A": "zAAx", "y": "iyzv"}


class Face:
    def __init__(self, back):
        self.g = [["."] * N for _ in range(N)]
        self.back = back

    def put(self, x, y, key):
        if 0 <= x < N and 0 <= y < N:
            self.g[y][x] = key

    def fill(self, x0, y0, x1, y1, key):
        for y in range(y0, y1):
            for x in range(x0, x1):
                self.put(x, y, key)

    def ball(self, cx, cy, rx, ry, ramp, keep=None):
        """An ellipse in `ramp`, its shade, itself and its light, lit from the
        top left; only where `keep` says, if it does."""
        for y in range(N):
            for x in range(N):
                dx, dy = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
                if dx * dx + dy * dy > 1 or (keep and not keep(x, y)):
                    continue
                lit = -(dx * 0.75 + dy * 0.6)
                self.put(x, y, ramp[2] if lit > 0.52 else ramp[0] if lit < -0.48 else ramp[1])

    def lines(self, points, key):
        for (x, y) in points:
            self.put(x, y, key)

    def rows(self):
        """The figure on its wall, a dark line round it."""
        out = []
        for y in range(N):
            row = ""
            for x in range(N):
                key = self.g[y][x]
                if key == ".":
                    near = any(
                        0 <= x + dx < N and 0 <= y + dy < N and self.g[y + dy][x + dx] != "."
                        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
                    )
                    key = "k" if near else self.back(x, y)
                row += key
            out.append(row)
        return out


def boards(light, dark):
    """A wall of boards behind them, a home's."""
    return lambda x, y: dark if y % 6 == 5 else light


def bust(face, skin, shirt, fold, wide=13):
    """Shoulders, neck and collar."""
    face.ball(18, 39, wide, 11, (fold, shirt, shirt))
    face.fill(15, 24, 21, 30, skin[0])
    face.fill(15, 27, 20, 30, skin[1])
    face.lines([(14, 29), (15, 30), (16, 31), (17, 32), (18, 32), (19, 31), (20, 30), (21, 29)], fold)


def head(face, skin, wide=8.5, tall=9.5):
    face.ball(18, 17, wide, tall, skin[:3])
    # The ears, and the jaw's shade on the neck.
    for x in (9, 26):
        face.fill(x, 16, x + 1, 20, skin[1 if x == 9 else 0])


def features(face, skin, frame, eyes="h", brow="h", smile=0, blush=True, old=False):
    # Eyes three high, a glint in each; shut, a lash line.
    for x in (13, 20):
        if frame == 2:
            face.fill(x, 18, x + 3, 19, "i" if skin[1] != "y" else "h")
        else:
            face.fill(x, 15, x + 3, 19, "w")
            face.fill(x + 1, 15, x + 3, 19, eyes)
            face.put(x + 1, 16, "w")
            face.fill(x, 15, x + 3, 16, "h")
        face.fill(x, 13, x + 3, 14, brow)
    # The nose: its shade below, to the right.
    face.lines([(18, 18), (18, 19), (18, 20), (17, 20)], skin[0])
    face.put(17, 19, skin[2])
    if blush:
        for x in (12, 22):
            face.fill(x, 20, x + 2, 21, "x" if skin[1] != "y" else "v")
    if old:
        face.lines([(13, 20), (22, 20), (14, 22), (22, 22)], skin[0])
    if frame == 1:
        face.fill(16, 22, 20, 25, "u")
        face.fill(16, 22, 20, 23, "w")
        face.fill(17, 24, 19, 25, skin[3])
    else:
        face.fill(16, 23, 20, 24, skin[3] if skin[3] != "x" else "v")
        if smile:
            face.lines([(15, 22), (20, 22)], "v")


def mabel(frame):
    f = Face(boards("u", "h"))
    skin = SKINS["z"]
    # The bun behind, then the knot of hair on top.
    f.ball(18, 5.5, 5, 4.5, "pqS")
    bust(f, skin, "v", "u")
    f.ball(18, 14, 10.5, 9.5, "pqS")
    head(f, skin)
    # Hair parted off her brow.
    f.ball(18, 9, 9.5, 5, "pqS", lambda x, y: y < 12 - abs(x - 17.5) * -0.12 and not (y > 9 and 13 < x < 22))
    f.lines([(12, 9), (13, 8), (15, 7), (22, 8), (23, 9), (18, 3), (16, 4)], "S")
    features(f, skin, frame, brow="q", smile=1, old=True)
    # Round glasses, and a brooch.
    for x in (12, 19):
        f.lines([(x, 15), (x, 16), (x, 17), (x, 18), (x + 4, 15), (x + 4, 16), (x + 4, 17), (x + 4, 18)], "o")
        f.lines([(x + 1, 14), (x + 2, 14), (x + 3, 14), (x + 1, 19), (x + 2, 19), (x + 3, 19)], "o")
    f.lines([(17, 16), (18, 16)], "o")
    f.lines([(17, 33), (18, 33), (17, 34), (18, 34)], "E")
    f.put(18, 34, "F")
    return f


def otto(frame):
    f = Face(boards("r", "k"))
    skin = SKINS["A"]
    bust(f, skin, "s", "r", 14)
    head(f, skin, 9, 10)
    # What hair he has, over the ears.
    f.fill(8, 13, 11, 18, "q")
    f.fill(25, 13, 28, 18, "p")
    f.lines([(8, 13), (8, 14), (9, 13)], "S")
    features(f, skin, frame, brow="w", blush=True, old=False)
    # A full white beard round the mouth, and a mustache over it.
    mouth = [(x, y) for y in range(22, 25) for x in range(16, 20)]
    f.ball(18, 24.5, 9, 6.5, "SwS", lambda x, y: y > 20 and (x, y) not in mouth)
    f.lines([(14, 22), (15, 21), (16, 21), (17, 21), (18, 21), (19, 21), (20, 21), (21, 22), (15, 22), (20, 22)], "w")
    f.lines([(14, 26), (17, 28), (20, 27), (22, 25), (12, 24)], "S")
    f.fill(12, 13, 16, 14, "w")
    f.fill(20, 13, 24, 14, "w")
    # Braces.
    f.fill(10, 31, 12, N, "F")
    f.fill(24, 31, 26, N, "F")
    return f


def june(frame):
    f = Face(boards("s", "r"))
    skin = SKINS["A"]
    # Long fair hair down past the shoulders.
    f.ball(18, 15, 11.5, 11, "FEE")
    f.fill(7, 15, 12, 31, "E")
    f.fill(24, 15, 29, 31, "F")
    f.lines([(7, y) for y in range(28, 31)] + [(28, y) for y in range(28, 31)], ".")
    f.lines([(9, y) for y in range(18, 29)] + [(26, y) for y in range(18, 29)], "F")
    bust(f, skin, "g", "f", 12)
    f.fill(8, 24, 11, 31, "E")
    f.fill(25, 24, 28, 31, "F")
    head(f, skin, 8.5, 9.5)
    # A fringe swept to the right.
    f.ball(18, 9, 9.8, 5.5, "FEE", lambda x, y: y < 9 + (x - 10) * 0.32)
    f.lines([(12, 7), (13, 6), (14, 6), (15, 5), (11, 9), (19, 5)], "w")
    f.lines([(20, 9), (21, 10), (17, 8), (23, 11)], "F")
    features(f, skin, frame, eyes="f", brow="F", smile=1)
    # A blue ribbon in her hair.
    f.lines([(25, 8), (26, 9), (27, 8), (25, 10), (27, 10)], "t")
    f.put(26, 9, "w")
    return f


def hank(frame):
    f = Face(boards("f", "e"))
    skin = SKINS["z"]
    bust(f, skin, "E", "F", 14)
    head(f, skin, 9, 10)
    features(f, skin, frame, brow="i", blush=False)
    # A short brown beard.
    f.ball(18, 23.5, 8.8, 5.5, "hii", lambda x, y: y > 19 and not (15 < x < 20 and 21 < y < 25) and y > 22 - abs(x - 17.5) * 0.4)
    f.fill(14, 21, 22, 22, "i")
    # A soft fishing hat, a lure in its band.
    f.ball(18, 9, 8.5, 7, "mnn", lambda x, y: y < 11)
    f.fill(6, 10, 30, 12, "n")
    f.fill(5, 11, 31, 12, "m")
    f.fill(8, 12, 28, 13, skin[0])
    f.fill(10, 8, 26, 10, "l")
    f.lines([(12, 4), (13, 3), (14, 3), (11, 6)], "A")
    f.lines([(22, 8), (23, 7), (23, 9)], "x")
    f.put(23, 8, "w")
    f.lines([(17, 33), (17, 35)], "F")
    return f


def rosa(frame):
    f = Face(boards("m", "l"))
    skin = SKINS["y"]
    f.ball(18, 15, 11.5, 11.5, "hhi")
    f.fill(7, 15, 12, 29, "h")
    f.fill(24, 15, 29, 29, "h")
    f.lines([(7, 28), (28, 28)], ".")
    bust(f, skin, "t", "s", 13)
    head(f, skin, 8.5, 9.5)
    # Dark hair parted in the middle, a grey strand in it.
    f.ball(18, 10, 10, 6.5, "hhi", lambda x, y: y < 7 + abs(x - 17.5) * 0.75)
    f.lines([(12, 8), (11, 9), (13, 7), (10, 11)], "q")
    f.lines([(24, 8), (25, 10), (22, 6)], "i")
    features(f, skin, frame, smile=1, old=True, blush=False)
    # Gold earrings and beads.
    f.fill(9, 20, 10, 22, "E")
    f.fill(26, 20, 27, 22, "E")
    f.lines([(13, 30), (15, 32), (17, 33), (19, 33), (21, 32), (22, 30)], "x")
    return f


def nell(frame):
    f = Face(boards("d", "c"))
    skin = SKINS["z"]
    # Two plaits, under a wide straw hat.
    bust(f, skin, "x", "v", 13)
    for x, key in ((8, "O"), (25, "O")):
        f.fill(x, 17, x + 3, 30, key)
        for y in range(18, 30, 3):
            f.lines([(x, y), (x + 1, y + 1), (x + 2, y)], "i")
        f.fill(x, 28, x + 3, 29, "t")
    head(f, skin, 8.5, 9.5)
    features(f, skin, frame, eyes="f", brow="i", smile=1)
    f.lines([(13, 20), (15, 20), (20, 20), (22, 21), (14, 21)], "y")
    f.ball(18, 10, 9.5, 4, "iOO", lambda x, y: y > 9 and abs(x - 17.5) > 4)
    f.ball(18, 8, 8.5, 7, "FEE", lambda x, y: y < 9)
    f.ball(18, 10, 16, 3.4, "FEE")
    f.fill(10, 7, 26, 9, "v")
    f.lines([(4, 11), (8, 12), (14, 12), (20, 12), (26, 12), (30, 11)], "F")
    f.lines([(12, 4), (13, 3), (14, 3), (15, 2)], "w")
    # Overall straps.
    f.fill(11, 31, 14, N, "s")
    f.fill(22, 31, 25, N, "s")
    f.put(12, 33, "E")
    f.put(23, 33, "E")
    return f


def teo(frame):
    f = Face(boards("g", "f"))
    skin = SKINS["y"]
    bust(f, skin, "n", "m", 14)
    f.ball(18, 13, 9.8, 9, "hhi")
    head(f, skin, 8.5, 9.8)
    # Short dark hair, a tuft up at the front.
    f.ball(18, 9, 9.3, 5.2, "hhi", lambda x, y: y < 10 + (abs(x - 17.5) > 7) * 4)
    f.lines([(13, 4), (14, 3), (15, 3), (17, 3), (18, 2), (19, 3), (21, 4)], "h")
    f.lines([(13, 6), (14, 5), (16, 5), (19, 5)], "i")
    features(f, skin, frame, smile=1, blush=False)
    # His apron's bib, and a pencil in it.
    f.fill(12, 32, 25, N, "j")
    f.fill(12, 31, 14, 32, "j")
    f.fill(23, 31, 25, 32, "j")
    f.fill(12, 32, 25, 33, "i")
    f.fill(21, 30, 22, 34, "E")
    f.put(21, 29, "h")
    return f


def main():
    out = ["# The townsfolk's faces for the talk box (D112). Written by\n# `scripts/make_faces.py`; edit the art there.\n"]
    for paint in (mabel, otto, june, hank, rosa, nell, teo):
        frames = "\n\n".join("\n".join(paint(frame).rows()) for frame in range(3))
        out.append(f"sprite face_{paint.__name__}\norigin 0 0\n{frames}\n")
    OUT.write_text("\n".join(out), newline="\n")


if __name__ == "__main__":
    main()
