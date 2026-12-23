"""Writes `assets/nature.sprites`: the small life of the ground and the water
(D112, `src/nature.rs`). `sprig`, what grows in the grass of spring, summer and
fall; `reed`, at the water's edge; `pad`, lily pads on a pond; `ice`, along
winter's banks; `frost`, on winter's yard and
paving; `deck`, a bridge's planks; `kiln_fire` and
`grate_fire`, in the doors of the kilns; `litter`, fall's leaves under a maple; and `church_bell`, the
bell as it swings.

A sprig and a reed are three frames a look: still, leaning left and leaning
right, their upper rows moved a pixel. Sprigs are four looks a season, spring's
first, then summer's and fall's. No shade and no outline, so stalks stay thin.

Python's standard library alone, run by hand: `python scripts/make_nature.py`.
The same bytes every run; an edit to the art goes here, not in the file.
"""

import pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "nature.sprites"

SPRIGS = [
    # Spring: daisies, bluebells, buttercups, new grass.
    ["..w......", ".wFw..w..", "..w..wFw.", "..b...w..", ".cb..b.d.", "..bc.bcb.", "...bcbb.."],
    ["...t.....", "..tt..t..", "..ts.tt..", "...b.ts..", ".d.b.b.d.", "..cb.bc..", "...bcb..."],
    [".F....F..", "FFE..FFE.", ".b.F..b..", ".b.b.b...", "..cbcb.d.", "..bcbbc..", "...bcb..."],
    ["...G.....", ".G.d..G..", ".d.d.Gd..", "..dcdd.G.", ".cdccdcd.", "..cbcbc..", "...bcb..."],
    # Summer: seed grass, poppies, white clover, thick grass.
    ["..n...n..", ".n..n..n.", ".d..d..d.", "..d.dd.d.", "..cdcdd..", "..bcbcb..", "...bab..."],
    [".x.......", "xvx...x..", ".v...xvx.", ".b....v..", ".cb..b.c.", "..bc.bcb.", "...bab..."],
    [".w...w...", "wSw.wSw..", ".b...b.w.", ".cb.bcwSw", "..cbcb.b.", ".bccbcbc.", "..bab.b.."],
    ["....d....", ".d..c..d.", ".c.dc.dc.", "..cdcdc..", ".bcbcbcb.", "..babab..", "...aba..."],
    # Fall: dry grass, mushrooms, asters, a drift of leaves.
    ["..F...F..", ".F..F..n.", ".n..E..n.", "..nFn.n..", "..EnEnn..", "..mEmEm..", "...mlm..."],
    [".........", "...xx....", "..xwvx...", ".xvxxvx..", "...ww.xx.", "...wwxwvx", "...qw..w."],
    ["..t...t..", ".tFt.tFt.", "..t...t..", "..bt..b..", ".mb.b.bm.", "..mb.bm..", "...mbm..."],
    [".........", ".........", "....O....", ".E.OEO.x.", "O.xOxEOE.", ".OEOFxOxO", "..xE.OE.."],
]

REEDS = [
    ["..i......", "..i...i..", "..i.d.i..", "..b.c.i..", ".cb.c.b..", ".cb.bcb.d", "..bcbcb.c", "..bcbcbc.", "..abcbab.", "...ababa."],
    [".....d...", ".d...c...", ".c..dc..d", ".c..c..dc", "..c.c.c..", "..cbc.c..", "..bcbcb..", "..bcbcb..", "..ababa..", "...aba..."],
    ["....i....", ".i..i....", ".i..i..d.", ".i.cb..c.", ".b.cb.cb.", ".bc.b.cb.", "..cbbcb..", "..bcbcb..", "..babab..", "...aba..."],
]
# Winter's, dry and standing in the ice.
DRY = {"a": "h", "b": "m", "c": "n", "d": "F", "i": "i"}

PADS = [
    [".bccc..", "bcddcc.", "bcc.ccc", ".bbccb."],
    [".cc..", "bcdc.", "bc.cb", ".bbb."],
    [".bcc....", "bcdcc.cc", "bcc.cbcd", ".bbb..bb"],
    ["...w...", "..wzw..", ".bwFwc.", "bccwccc", ".bbccb."],
]

ICE = [
    ["...SSSSS....", ".SSwwwSSSS..", "SSwSSSSSwSSS", "SSSSSSwwSSSS", "SSSSwSSSSSSS", ".SSSSSSSSSS.", "..SSqSSSS...", "....SSS....."],
    ["..SSSS......", ".SSSwwSSSS..", "SSSSSSSwwSS.", "SSwwSSSSSSSS", "SSSSSSSSwSSS", "SSSSSqSSSSS.", ".SSSSSSSSS..", "...SSSS....."],
    [".....SSSS...", "..SSSwSSSSS.", ".SSwwSSSSSSS", "SSSSSSSSwwSS", "SSSqSSSSSSSS", ".SSSSwwSSSS.", "..SSSSSSSS..", ".....SS....."],
]

# Winter's frozen yard: two pairs of ruts, an iced puddle and crumbs of snow;
# then, by `drift`, what is left of the snow on the square's paving.
FROST = [
    ["....................", "...lllllll..........", ".lll....lllll.......", "...........llllll...", "...............lll..", "....llllll..........", "..lll...lllll.......", "...........lllll....", "...................."],
    ["...ll.....ll........", "...ll.....ll........", "....ll.....ll.......", "....ll.....ll.......", "....ll......ll......", ".....ll.....ll......", ".....ll.....ll......", "......l......l......", "...................."],
    ["....................", ".......lllll........", ".....llSSSSSll......", "....lSSwwSSSSSl.....", "...lSSSSSSSttSSl....", "...lSttSSSSSSSSl....", "....lSSSSSwwSl......", "......lllllll.......", "...................."],
    ["....................", ".....w.......S......", "...SSwS.............", "....SS.....S.ww.....", "..........SSwwwS....", "...S.......SSSS.....", "......S.............", "............S.......", "...................."],
]

# The fire in a burning kiln's door, and behind the big one's grate, whose bars
# show between its rows.
FIRE = [
    ["......", "..x...", ".xO.x.", ".OEOxx", "xOEEOx", "xEwEEO"],
    ["......", "...x..", ".x.Ox.", "xOxEO.", "xEOEEx", "OEEwEO"],
    ["..x...", "..xx..", ".xOOx.", "xOEOx.", "xEEEOx", "OEwwEx"],
    ["......", "....x.", ".x.xOx", ".OxOEO", "xEOEEx", "OEEEwO"],
]
GRATE = [
    ["..x..x..", ".xO.xOx.", "........", "xOExOEOx", "OEEOEEEO", "........", "EEwEEwEE"],
    [".x...x..", "xOx.xO.x", "........", "OEOxOEOx", "EEEOEEOO", "........", "EwEEEEwE"],
    ["...x..x.", ".x.Ox.Ox", "........", "xOOEOxEO", "OEEEEOEE", "........", "EEEwEEEw"],
    ["..x...x.", ".OxxxOx.", "........", "xEOxOEOx", "OEEOEEEO", "........", "wEEEwEEE"],
]

LITTER = [
    [
        "......E..O..x.......",
        "..O..x..E..O...E.O..",
        ".E..O.OE.xO..OE..x..",
        "x..E.xO.EO.xE.O.E..O",
        ".O.xE.OxE.OEx.OxO.E.",
        "..E.O.xE.O.xO.E..O..",
        "....x..O.E..O..x....",
    ],
    [
        ".....x...E..O.......",
        "...E..O.x..E..Ox....",
        "O.x.OE..OE.O.E..O.E.",
        ".E.O.xEO.xEO.OxE.O..",
        "..Ox.E.O.E.x.EO..x..",
        ".E...O.xO.O.E..O....",
        "......E...x..O......",
    ],
]


# The church's bell on its swing, over the tower's open top: mouth to the left,
# then to the right.
BELL = [
    "hhhhhhFFhhhh",
    "hhhhhEEEEhhh",
    "hhhhFEEEEhhh",
    "hhhFEEEEhhhh",
    "hhhFEEEEhhhh",
    "hhEFEEEEhhhh",
    "hEFEEEEhhhhh",
    "hhhEEFhhhhhh",
    "hhhhhhhhhhhh",
    "hhhhhhhhhhhh",
]


def lean(rows, over):
    """`rows` with the upper part moved `over`, a pixel at mid height and one
    more at the very top of a tall one."""
    tall = len(rows)
    out = []
    for y, row in enumerate(rows):
        by = over if y < tall - 3 else 0
        if tall > 8 and y < 3:
            by = 2 * over
        width = len(row)
        out.append("".join(row[x - by] if 0 <= x - by < width else "." for x in range(width)))
    return out


def pad(rows, width, height, bottom=True):
    side = (width - max(map(len, rows))) // 2
    rows = [("." * side + row).ljust(width, ".") for row in rows]
    blank = ["." * width] * (height - len(rows))
    return blank + rows if bottom else rows + blank


def deck(seed, side):
    """A cell of a bridge's or a jetty's deck: two planks across, a lit edge,
    a dark gap under each and a knot or a split here and there; `side` is -1
    or 1 at the deck's edge, where a beam runs along and is nailed, or 0."""
    noise = lambda x, y: ((x * 374761393 + y * 668265263 + seed * 69069) * 1274126177 >> 9 & 1023) / 1023
    rows = []
    for y in range(8):
        plank, at = y // 4, y % 4
        tone = "i" if noise(plank, 77) > 0.4 else "j"
        row = ""
        for x in range(8):
            key = "h" if at == 3 else "n" if at == 0 and tone == "j" else "j" if at == 0 else tone
            if at in (1, 2) and noise(x // 3, y * 5 + plank) > 0.8:
                key = "h" if tone == "i" else "i"
            row += key
        rows.append(row)
    if side:
        for y in range(8):
            edge = "h" if y % 4 == 3 else "j"
            row = rows[y]
            nail = "q" if y % 4 == 1 else row[2]
            row = "h" + edge + nail + row[3:]
            rows[y] = row if side < 0 else row[::-1]
    return rows


def drift(seed):
    """A thin patch of snow, blown ragged: whole in the middle, crumbs at its
    edge, most of it in shade."""
    noise = lambda x, y, salt: ((x * 374761393 + y * 668265263 + salt * 974711 + seed * 69069) * 1274126177 >> 9 & 1023) / 1023
    out = []
    for y in range(9):
        row = ""
        for x in range(20):
            blob = noise(x // 5, y // 3, 1) * 0.4 + noise(x, y, 2) * 0.45
            far = ((x - 9.5) / 10) ** 2 + ((y - 4) / 4.5) ** 2
            snow = blob + 0.1 - far * 0.55
            row += "w" if snow > 0.68 else "S" if snow > 0.3 else "."
        out.append(row)
    return out


# Rain standing in the hollows: wet earth round it, its far bank dark, and the
# grey sky lying in streaks on it. Three for the bare ground, three small.
PUDDLES = [
    [
        "......lllllllll........",
        "...lllrrrrrrrrrlll.....",
        "..lrrrrsssssssrrrrll...",
        ".lrrssssssssssssssrrl..",
        ".lrsssqqqqqsssssssssrl.",
        "..lsssssssssssqqqqsssl.",
        "...llsssqqqsssssssssl..",
        ".....lllssssssssslll...",
        "........lllllllll......",
    ],
    [
        ".......................",
        ".........llllllll......",
        ".....llllrrrrrrrrll....",
        "...llrrrrrssssssrrrl...",
        "...lrrssssssqqqssssrl..",
        "...lsssqqqqssssssssl...",
        "....llssssssssssslll...",
        "......llllsssslll......",
        "..........llll.........",
    ],
    [
        "............lllll......",
        ".........lllrrrrrl.....",
        "....llllllrrrssssrl....",
        "..llrrrrrrssssssssl....",
        "..lrrsssssssqqqqssl....",
        "..lssqqqqssssssssl.....",
        "...lssssssssssslll.....",
        "....lllllllllll........",
        ".......................",
    ],
    [
        ".......................",
        ".......................",
        ".........llllll........",
        ".......llrrrrrrl.......",
        ".......lrsssssssl......",
        ".......lssqqqsssl......",
        "........lllllll........",
        ".......................",
        ".......................",
    ],
    [
        ".......................",
        ".......................",
        ".......lllll...........",
        "......lrrrrrlllll......",
        "......lrssssrrrrrl.....",
        ".......lsssqqqsssl.....",
        "........llllllsll......",
        ".............ll........",
        ".......................",
    ],
    [
        ".......................",
        ".......................",
        "..........lllll........",
        "........llrrrrl........",
        "........lrssqssl.......",
        "........lssssll........",
        ".........llll..........",
        ".......................",
        ".......................",
    ],
]

# What lies about on bare ground: pebbles, chips off the axe, bark, a rut's end,
# a blade or two of grass and a weed in flower.
SCRAPS = [
    [".........", "..qq.....", ".qppl.q..", "..ll.ppl.", ".....ll.."],
    [".........", "..z...A..", ".AzA.zl..", "..l.A..z.", ".....l..."],
    [".........", ".ii......", ".lhii.i..", "...ll.hi.", ".......l."],
    ["llllll...", ".........", "...lllll.", ".........", "........."],
    ["..c......", ".dc.d....", "..cdb.c..", "..bcb.bd.", "...l...b."],
    ["...F.....", "..FEF.w..", ".d.c.wFw.", "..cbd.b..", "...bbcb.."],
]
# The moon that crosses the dark as the logger sleeps.
MOON = [
    [
        ".....FFFF.....",
        "...FFwwFF.....",
        "..FwwwF.......",
        ".FFwwF........",
        ".FwwF.........",
        "FFwwF.........",
        "FwwwF.........",
        "FwwwF.........",
        "FFwwFF......F.",
        ".FwwwFF...FFF.",
        ".FFwwwFFFFFF..",
        "..FFwwwwwFF...",
        "...EFFFFFE....",
        ".....EEEE.....",
    ]
]
RIPPLE = [
    [".......", "...q...", "......."],
    ["..qqq..", ".q...q.", "..qqq.."],
    [".qq.qq.", "q.....q", ".qq.qq."],
]


def sprite(name, origin, frames):
    return f"sprite {name}\norigin {origin[0]} {origin[1]}\n" + "\n\n".join("\n".join(frame) for frame in frames) + "\n"


def flat(frame, key):
    """A frame's shape all in one color: the ice's edge, and the thin ice past it."""
    return ["".join(key if c != "." else c for c in row) for row in frame]


def petals(frame):
    """What lies under a maple in blossom: the leaves' places, thinner, in petals."""
    return ["".join({"E": "A", "O": "w", "x": "." if (x + y) % 3 else "z"}.get(c, c) for x, c in enumerate(row)) for y, row in enumerate(frame)]


def main():
    sprigs = []
    for index, look in enumerate(SPRIGS):
        rows = pad(look, 11, 7)
        # Mushrooms and a drift of leaves stay as they are.
        sprigs += [rows] * 3 if index in (9, 11) else [rows, lean(rows, -1), lean(rows, 1)]
    dry = [["".join(DRY.get(key, key) for key in row) for row in look] for look in REEDS]
    reeds = [each for look in REEDS + dry for each in (lambda r: (r, lean(r, -1), lean(r, 1)))(pad(look, 13, 10))]
    out = [
        "# The small life of the ground and the water (D112). Written by\n# `scripts/make_nature.py`; edit the art there.\n",
        sprite("sprig", (5, 7), sprigs),
        sprite("reed", (6, 10), reeds),
        sprite("pad", (4, 3), [pad(look, 8, 5) for look in PADS]),
        sprite("ice", (6, 4), ICE + [flat(frame, key) for key in "qt" for frame in ICE]),
        sprite("litter", (10, 4), LITTER + [petals(frame) for frame in LITTER]),
        sprite("frost", (10, 4), FROST + [drift(seed) for seed in (3, 8, 11)]),
        sprite("puddle", (11, 4), PUDDLES),
        sprite("scrap", (4, 3), SCRAPS),
        sprite("moon", (7, 7), MOON),
        sprite("ripple", (3, 1), RIPPLE),
        sprite("deck", (0, 0), [deck(seed, side) for side in (0, -1, 1) for seed in (2, 5, 9)]),
        sprite("kiln_fire", (0, 6), FIRE),
        sprite("grate_fire", (0, 7), GRATE),
        sprite("church_bell", (6, 4), [BELL, [row[::-1] for row in BELL]]),
    ]
    OUT.write_text("\n".join(out), newline="\n")


if __name__ == "__main__":
    main()
