"""The game's music (D113), written to assets/music_*.wav.

Six short tunes, each played once and followed by quiet: one for each season's
days, one for the nights and one for the town. They are one family: the tune of
spring, mi re do sol la do, is winter's played slowly with the bells of ice over
it, and fall's in a minor key as a waltz.

No recording is used. Every note is made here as a string, a bar or a reed
sounds: a sum of partials, each dying at its own rate, high ones first.

- `guitar`: a nylon string plucked a fifth of the way along, two decays a
  little out of tune, a wooden body's three resonances, the fingertip's thump.
- `piano`: an upright with felt over its strings: soft partials a little sharp,
  three strings to a note, a quick fall and then a long one.
- `celesta` and `kalimba`: struck bars, a pure tone and a short high one.
- `reed`: a small accordion, two reeds a few cents apart.
- `pad`: many soft voices swelling in and out, under the nights and the snow.
- `bass`: a plucked double bass, with partials a phone's speaker can play.

A small wooden room (`room`) is laid over the lot. A tune is written below as
text, a bar between each `|`, `NOTE:BEATS` with a beat when left out and `r`
for a rest, over the chords of its guitar or piano. A bar that does not add up
fails.

Each file is one channel, since the engine mixes music down to one, of 8-bit
samples at 16,000 a second (`thin`): the instruments are soft ones with nothing
over 7 kHz to lose, and the six pack to half of what 16 bits would in the zips
of the game. `--full` writes them as they were before that.

It needs numpy, and is no part of the game's build. It is seeded, so it writes
the same tunes each run:

    python scripts/make_music.py            every tune
    python scripts/make_music.py spring     one
    python scripts/make_music.py --full DIR and each at full quality in DIR
"""

import sys
import wave
import zlib
from pathlib import Path

import numpy as np

RATE = 44_100
OUT_RATE = 16_000
ASSETS = Path(__file__).resolve().parent.parent / "assets"
STEPS = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def hertz(name):
    """The pitch of a note: `A4` is 440, `F#5`, `Bb3`."""
    step = STEPS[name[0]] + name.count("#") - name[1:].count("b")
    return 440.0 * 2 ** ((step + 12 * (int(name[-1]) + 1) - 69) / 12)


# ---------------------------------------------------------------- instruments


def ring(partials, seconds):
    """A sum of sines, each (hertz, level, seconds to fall by 1/e, phase)."""
    t = np.arange(int(seconds * RATE)) / RATE
    out = np.zeros(len(t))
    for hz, level, fall, phase in partials:
        if hz < 0.45 * RATE and level > 1e-5:
            length = min(len(t), int(9 * fall * RATE) + 1)
            out[:length] += level * np.exp(-t[:length] / fall) * np.sin(2 * np.pi * hz * t[:length] + phase)
    return out


def ends(sound, attack, held, release):
    """`sound` rising over `attack` and let go after `held` seconds."""
    n = len(sound)
    t = np.arange(n) / RATE
    rise = np.minimum(1.0, t / attack)
    let_go = np.exp(-np.maximum(0.0, t - held) / release)
    out = sound * (0.5 - 0.5 * np.cos(np.pi * rise)) * let_go
    tail = min(n, int(0.02 * RATE))
    out[n - tail :] *= np.linspace(1, 0, tail)
    return out


def hush(rng, seconds, low, high):
    """Noise between `low` and `high` hertz."""
    n = int(seconds * RATE)
    size = max(n, 4096)
    shape = np.fft.rfft(rng.standard_normal(size))
    hz = np.fft.rfftfreq(size, 1 / RATE)
    shape *= 1 / (1 + (low / np.maximum(hz, 1)) ** 4) / (1 + (hz / high) ** 4)
    out = np.fft.irfft(shape, size)[:n]
    return out / (np.max(np.abs(out)) + 1e-9)


def body(hz):
    """What a guitar's box adds at a pitch: its air and its two plates."""
    gain = 0.75
    for at, width, level in ((108, 30, 0.7), (205, 45, 0.55), (410, 110, 0.35)):
        gain += level / (1 + ((hz - at) / width) ** 2)
    return gain


def guitar(rng, hz, held, vel):
    bright = 1100 + 2300 * vel
    partials = []
    for k in range(1, 36):
        f = hz * k * np.sqrt(1 + 0.00006 * k * k)
        if f > 9000:
            break
        level = abs(np.sin(np.pi * k * 0.21)) / k**1.15 * np.exp(-f / bright) * body(f)
        fall = 1.9 * (196 / hz) ** 0.45 / (1 + (f / 1500) ** 1.25)
        partials.append((f * (1 + rng.normal(0, 0.0001)), 0.7 * level, fall, rng.uniform(-0.3, 0.3)))
        partials.append((f * 1.0007, 0.3 * level, fall * 1.7, rng.uniform(-0.3, 0.3)))
    out = ends(ring(partials, min(held + 0.7, 5.0)), 0.0035, held, 0.10)
    thump = hush(rng, 0.05, 90, 420) * np.exp(-np.arange(int(0.05 * RATE)) / RATE / 0.012)
    nail = hush(rng, 0.03, 1200, 3000) * np.exp(-np.arange(int(0.03 * RATE)) / RATE / 0.005)
    out[: len(thump)] += 0.05 * thump
    out[: len(nail)] += 0.018 * vel * nail
    return out * vel


def piano(rng, hz, held, vel):
    bright = 650 + 1500 * vel
    stiff = 0.00028 * (hz / 262) ** 1.2
    partials = []
    for k in range(1, 24):
        f = hz * k * np.sqrt(1 + stiff * k * k)
        if f > 7000:
            break
        level = (0.55 + 0.45 * abs(np.sin(np.pi * k / 8.2))) / k**1.05 * np.exp(-(f - hz) / bright)
        fall = 1.5 * (262 / hz) ** 0.55 / (1 + (f / 1900) ** 1.1)
        phase = rng.uniform(0, 2 * np.pi)
        for cents, share, slow in ((-0.7, 0.40, 0.45), (0.0, 0.34, 1.0), (0.8, 0.26, 2.1)):
            partials.append((f * 2 ** (cents / 1200), share * level, fall * slow, phase))
    out = ends(ring(partials, min(held + 1.0, 6.5)), 0.007, held, 0.16)
    felt = hush(rng, 0.09, 60, 330) * np.exp(-np.arange(int(0.09 * RATE)) / RATE / 0.022)
    out[: len(felt)] += 0.075 * felt
    return out * vel


def celesta(rng, hz, held, vel):
    partials = [(hz, 0.8, 1.25 * (1047 / hz) ** 0.5, 0), (hz * 1.0012, 0.25, 1.9, 1.0), (hz * 4.02, 0.10 * vel, 0.16, 0), (hz * 2.0, 0.05, 0.5, 0)]
    return ends(ring(partials, 4.0), 0.004, 4.0, 0.3) * vel


def kalimba(rng, hz, held, vel):
    partials = [(hz, 0.85, 0.95 * (440 / hz) ** 0.4, 0), (hz * 1.0016, 0.2, 1.5, 0.7), (hz * 2.0, 0.07, 0.35, 0), (hz * 5.42, 0.07 * vel, 0.07, 0), (hz * 8.9, 0.02 * vel, 0.03, 0)]
    out = ends(ring(partials, 3.4), 0.003, 3.4, 0.3)
    thumb = hush(rng, 0.05, 140, 700) * np.exp(-np.arange(int(0.05 * RATE)) / RATE / 0.010)
    out[: len(thumb)] += 0.05 * thumb
    return out * vel


def bass(rng, hz, held, vel):
    partials = [(hz * k, (1.0, 0.75, 0.42, 0.22, 0.11, 0.06)[k - 1], 0.95 / k**0.6, rng.uniform(-0.4, 0.4)) for k in range(1, 7)]
    out = ends(ring(partials, held + 0.5), 0.010, held, 0.09)
    finger = hush(rng, 0.06, 80, 500) * np.exp(-np.arange(int(0.06 * RATE)) / RATE / 0.014)
    out[: len(finger)] += 0.06 * finger
    return out * vel


def reed(rng, hz, held, vel):
    n = int((held + 0.35) * RATE)
    t = np.arange(n) / RATE
    out = np.zeros(n)
    wobble = 0.0022 * np.sin(2 * np.pi * 4.6 * t + rng.uniform(0, 6)) * np.minimum(1, np.maximum(0, t - 0.35) / 0.5)
    for cents, share in ((-3.2, 0.52), (3.4, 0.48)):
        f = hz * 2 ** (cents / 1200)
        turn = 2 * np.pi * f * (t + np.cumsum(wobble) / RATE)
        for k in range(1, 22):
            if f * k > 5200:
                break
            shape = 1 / (1 + (f * k / 1500) ** 2) * (1 + 0.8 / (1 + ((f * k - 850) / 260) ** 2))
            out += share * shape / k**0.75 * np.sin(k * turn + k * 1.3 * share)
    swell = 0.80 + 0.20 * np.sin(np.pi * np.minimum(1, t / max(held, 0.1)))
    rise = np.minimum(1, t / 0.055)
    let_go = np.clip(1 - (t - held) / 0.11, 0, 1)
    return out * swell * (0.5 - 0.5 * np.cos(np.pi * rise)) * (0.5 - 0.5 * np.cos(np.pi * let_go)) * vel


def pad(rng, hz, held, vel):
    n = int((held + 2.2) * RATE)
    t = np.arange(n) / RATE
    out = np.zeros(n)
    for _ in range(4):
        f = hz * 2 ** (rng.normal(0, 5) / 1200)
        for k in range(1, 9):
            if f * k > 2600:
                break
            level = 1 / k * np.exp(-f * k / 620)
            slow = 1 + 0.35 * np.sin(2 * np.pi * rng.uniform(0.07, 0.31) * t + rng.uniform(0, 6))
            out += level * slow * np.sin(2 * np.pi * f * k * t + rng.uniform(0, 6))
    rise = np.minimum(1, t / min(1.6, 0.6 * held))
    let_go = np.clip(1 - (t - held) / 2.2, 0, 1)
    return 0.25 * out * np.sin(0.5 * np.pi * rise) ** 2 * np.sin(0.5 * np.pi * let_go) ** 2 * vel


# ----------------------------------------------------------------- the paper


class Tune:
    """Notes on beats, in parts, each part an instrument with a level and how
    much of the room it is heard in."""

    def __init__(self, name, bpm, bar, swing=0.0, slows=None):
        self.name, self.bpm, self.bar, self.swing = name, bpm, bar, swing
        self.slows = slows  # (from beat, to beat, times as long at the end)
        self.rng = np.random.default_rng(zlib.crc32(name.encode()))
        self.parts = {}
        self.notes = []

    def part(self, name, make, level, wet, echo=None):
        self.parts[name] = (make, level, wet, echo)
        return name

    def seconds(self, beat):
        """When a beat falls: swung, and slowing where the tune does."""
        whole, off = int(beat // 1), beat % 1
        if self.swing and off:
            off = off + self.swing * (off if off <= 0.5 else 1 - off)
        beat = whole + off
        if self.slows:
            start, end, times = self.slows
            if beat > start:
                past = min(beat, end) - start
                beat += (times - 1) * past * past / (2 * (end - start)) + max(0, beat - end) * (times - 1)
        return 0.05 + beat * 60 / self.bpm

    def note(self, part, beat, name, beats, vel):
        self.notes.append((part, beat, name, beats, vel))

    def line(self, part, bar, text, vel, legato=1.0):
        """A melody from bar `bar`, counted from 0. The first of a bar and the
        long notes a little louder, as a hand plays."""
        beat = bar * self.bar
        for index, words in enumerate(text.split("|")):
            start = beat
            for word in words.split():
                name, _, beats = word.partition(":")
                beats = float(beats or 1)
                if name != "r":
                    strong = 1.06 if beat == start else 0.97
                    self.note(part, beat, name, beats * legato, vel * strong * (1.05 if beats >= 1.5 else 1.0))
                beat += beats
            if abs(beat - start - self.bar) > 1e-6:
                raise SystemExit(f"{self.name}: bar {index} of a line of {part} has {beat - start} beats: {words}")
        return beat

    def picked(self, part, bar, chords, pattern, vel, ring=1.0):
        """`chords`, a bar each, picked by `pattern`: (beat, which string,
        beats held, level) in each bar."""
        for index, chord in enumerate(chords):
            strings = chord.split()
            for beat, string, beats, level in pattern:
                self.note(part, (bar + index) * self.bar + beat, strings[string % len(strings)], beats * ring, vel * level)

    def rolled(self, part, beat, chord, beats, vel, spread=0.045):
        for index, name in enumerate(chord.split()):
            self.note(part, beat + index * spread * self.bpm / 60, name, beats, vel * (0.92 + 0.03 * index))

    def play(self):
        """The tune as samples, its last note left to die away."""
        rng = self.rng
        last = max(self.seconds(b + n) for _, b, _, n, _ in self.notes)
        out = np.zeros(int((last + 7.5) * RATE))
        wet = np.zeros_like(out)
        for part, (make, level, share, echo) in self.parts.items():
            dry = np.zeros_like(out)
            for _, beat, name, beats, vel in (n for n in self.notes if n[0] == part):
                at = self.seconds(beat) + (rng.normal(0, 0.006) if make is not pad else 0)
                held = self.seconds(beat + beats) - self.seconds(beat)
                sound = make(rng, hertz(name), held, float(np.clip(vel * rng.normal(1, 0.05), 0.05, 1.2)))
                start = max(0, int(at * RATE))
                stop = min(len(dry), start + len(sound))
                dry[start:stop] += sound[: stop - start]
            if echo:
                beats, back, times = echo
                step = int(beats * 60 / self.bpm * RATE)
                whole = dry.copy()
                for index in range(1, times + 1):
                    later = np.zeros_like(dry)
                    later[index * step :] = dry[: len(dry) - index * step]
                    whole += back**index * soft(later, 2600 / index)
                dry = whole
            out += level * dry * (1 - 0.35 * share)
            wet += level * dry * share
        out += room(wet)
        out = soft(out, 9000)
        # The low strings 5 dB down, so they sit under the tune and do not boom,
        # and nothing under what a speaker plays.
        spectrum = np.fft.rfft(out)
        hz = np.fft.rfftfreq(len(out), 1 / RATE)
        shelf = 0.56 + 0.44 / (1 + (190 / np.maximum(hz, 1e-3)) ** 3)
        out = np.fft.irfft(spectrum * shelf / (1 + (38 / np.maximum(hz, 1e-3)) ** 6), len(out))
        # It ends where it is 62 dB under its loudest, over a last soft fall.
        loud = np.sqrt(np.convolve(out**2, np.ones(2205) / 2205, "same"))
        end = np.nonzero(loud > 10 ** (-62 / 20) * loud.max())[0][-1]
        out = out[: end + 1]
        fall = min(len(out), int(0.8 * RATE))
        out[-fall:] *= np.cos(np.linspace(0, np.pi / 2, fall)) ** 2
        return out


def soft(sound, hz):
    size = len(sound)
    spectrum = np.fft.rfft(sound)
    at = np.fft.rfftfreq(size, 1 / RATE)
    return np.fft.irfft(spectrum / np.sqrt(1 + (at / hz) ** 4), size)


def room(sound):
    """A small wooden hall: early echoes off its walls, then a soft wash whose
    highs die first."""
    rng = np.random.default_rng(1913)
    n = int(2.6 * RATE)
    t = np.arange(n) / RATE
    noise = np.fft.rfft(rng.standard_normal(n))
    hz = np.fft.rfftfreq(n, 1 / RATE)
    wash = np.zeros(n)
    for low, high, fall in ((120, 500, 0.62), (500, 1600, 0.50), (1600, 4200, 0.30)):
        band = np.fft.irfft(noise / (1 + (low / np.maximum(hz, 1)) ** 4) / (1 + (hz / high) ** 4), n)
        wash += band * np.exp(-t / fall)
    wash *= np.minimum(1, np.maximum(0, t - 0.014) / 0.03)
    wash *= 0.9 / np.sqrt(np.sum(wash**2))
    for at, level in ((0.011, 0.24), (0.017, -0.19), (0.026, 0.16), (0.037, -0.12), (0.049, 0.09)):
        wash[int(at * RATE)] += level
    size = len(sound) + n
    return np.fft.irfft(np.fft.rfft(sound, size) * np.fft.rfft(wash, size), size)[: len(sound)]


# ----------------------------------------------------------------- the tunes

# The bass on the beats and the chord between them, for a bar of four.
ROLLING = [(0, 0, 2, 1.0), (0.5, 3, 1.5, 0.62), (1, 1, 1, 0.74), (1.5, 2, 1.5, 0.58), (2, 0, 2, 0.86), (2.5, 4, 1.5, 0.62), (3, 1, 1, 0.70), (3.5, 3, 1, 0.52)]
# The same with room left in it.
EASY = [(0, 0, 3.5, 1.0), (1, 2, 2.5, 0.60), (1.5, 3, 2, 0.55), (2, 1, 2, 0.74), (2.5, 4, 1.5, 0.58), (3.5, 3, 1, 0.45)]
# A bar of three, picked up and down.
THREES = [(0, 0, 3, 1.0), (0.5, 1, 2.5, 0.56), (1, 2, 2, 0.60), (1.5, 3, 1.5, 0.58), (2, 2, 1, 0.52), (2.5, 1, 0.5, 0.44)]


def spring():
    """The thaw: a guitar in D, walking, and a piano that joins it."""
    tune = Tune("spring", 90, 4, slows=(80, 88, 1.45))
    pick = tune.part("pick", guitar, 0.50, 0.22)
    lead = tune.part("lead", guitar, 0.86, 0.30)
    keys = tune.part("keys", piano, 0.62, 0.34)
    low = tune.part("low", bass, 0.34, 0.10)
    D, G, Bm, A = "D3 A3 D4 F#4 A4", "G2 D3 G3 B3 D4", "B2 F#3 B3 D4 F#4", "A2 E3 A3 C#4 E4"
    Em, DF, A7, As = "E3 B2 G3 B3 E4", "F#2 D3 A3 D4 F#4", "A2 E3 G3 C#4 E4", "A2 E3 G3 D4 E4"
    theme = "F#5:1.5 E5:.5 D5 A4 | B4:2 D5:2 | F#5:1.5 E5:.5 F#5 A5 | E5:3 r"
    answer = "F#5:1.5 E5:.5 D5 B4 | B4 A4 G4:2 | A4 D5 E5:1.5 F#5:.5 | D5:3 r"
    first = [D, G, D, A, Bm, G, As, D]
    tune.picked(pick, 0, [D], ROLLING, 0.62)
    tune.picked(pick, 1, first, ROLLING, 0.60)
    tune.line(lead, 1, theme + " | " + answer, 0.72)
    tune.picked(pick, 9, [G, D, Em, A, G, DF, Em, A7], ROLLING, 0.56)
    tune.line(keys, 9, "D5 B4 D5 G5 | F#5:2 D5:2 | E5 G5 F#5 E5 | E5:1.5 C#5:.5 A4:2 | B4 D5 G5:1.5 F#5:.5 | F#5:1.5 E5:.5 D5:2 | B4 D5 E5:2 | E5:2 C#5 E5", 0.62, 1.1)
    for bar, name in enumerate("G2 D2 E2 A2 G2 F#2 E2 A2".split()):
        tune.note(low, 36 + 4 * bar, name, 2.6, 0.62)
    tune.picked(pick, 17, [D, G], ROLLING, 0.60)
    tune.picked(pick, 19, [As], EASY, 0.58)
    tune.line(lead, 17, "F#5:1.5 E5:.5 D5 A4 | B4:2 D5:2 | A4 D5 E5:1.5 F#5:.5 | D5:4", 0.70)
    tune.line(keys, 17, "r D5 F#5 D5 | r G5:3 | r:2 C#5:2 | r:4", 0.40)
    for bar, name in enumerate("D2 G2 A2".split()):
        tune.note(low, 68 + 4 * bar, name, 2.8, 0.60)
    tune.note(low, 80, "D2", 6, 0.55)
    tune.picked(pick, 20, [D], EASY, 0.50)
    tune.rolled(pick, 84, "D3 A3 D4 F#4 A4 D5", 7, 0.46, 0.07)
    return tune


def summer():
    """A long afternoon in G, in no hurry: guitar and a bass, swung a little."""
    tune = Tune("summer", 74, 4, swing=0.22, slows=(64, 74, 1.4))
    pick = tune.part("pick", guitar, 0.50, 0.22)
    lead = tune.part("lead", guitar, 0.84, 0.32)
    warm = tune.part("warm", pad, 0.13, 0.5)
    low = tune.part("low", bass, 0.40, 0.10)
    G, C, Am, D7 = "G2 D3 F#3 B3 D4", "C3 G3 E3 B3 E4", "A2 E3 G3 C4 E4", "D3 A3 A3 C4 F#4"
    Em, Bm, D = "E3 B2 G3 D4 E4", "B2 F#3 A3 D4 F#4", "D3 A3 F#3 A3 D4"
    one = "r D5 B4 D5 | E5:2.5 D5:.5 B4 | C5:1.5 B4:.5 A4 G4 | A4:3 r"
    two = "r D5 B4 D5 | G5:2 E5:2 | D5:1.5 B4:.5 A4 B4 | G4:3 r"
    Go, Co = "G2 D3 G3 B3 D4", "C3 G3 E3 G3 E4"
    chords = [G, C, Am, D7, G, Em, D7, Go]
    tune.picked(pick, 0, chords, EASY, 0.60)
    tune.line(lead, 0, one + " | " + two, 0.68)
    middle = [Em, Bm, Co, D, Em, Bm, Am, D7]
    tune.picked(pick, 8, middle, EASY, 0.55)
    tune.line(lead, 8, "B4:1.5 D5:.5 E5:2 | D5:1.5 B4:.5 F#4:2 | E4 G4 C5 B4 | A4:3 r | B4:1.5 D5:.5 E5 G5 | F#5:1.5 D5:.5 B4:2 | C5:1.5 B4:.5 A4 E4 | F#4:3 r", 0.66)
    for bar, name in enumerate("G2 C2 A2 D2 G2 E2 D2 G2 E2 B2 C2 D2 E2 B2 A2 D2".split()):
        tune.note(low, 4 * bar, name, 1.8, 0.62)
        tune.note(low, 4 * bar + 2.5, name, 1.2, 0.40)
    for bar, names in ((8, "G3 B3 E4"), (9, "F#3 B3 D4"), (10, "G3 C4 E4"), (11, "F#3 A3 D4"), (12, "G3 B3 E4"), (13, "F#3 B3 D4"), (14, "G3 C4 E4"), (15, "F#3 C4 D4")):
        for name in names.split():
            tune.note(warm, 4 * bar, name, 4, 0.7)
    tune.picked(pick, 16, [G], EASY, 0.52)
    tune.line(lead, 16, "r D5 B4 A4 | G4:4", 0.58)
    tune.note(low, 64, "G2", 3, 0.5)
    tune.rolled(pick, 68, "G2 D3 G3 B3 D4 B4", 7, 0.46, 0.08)
    return tune


def fall():
    """The leaves come down: spring's tune as a slow waltz in A minor."""
    tune = Tune("fall", 92, 3, slows=(75, 84, 1.45))
    keys = tune.part("keys", piano, 0.86, 0.36)
    pick = tune.part("pick", guitar, 0.42, 0.26)
    low = tune.part("low", bass, 0.34, 0.12)
    warm = tune.part("warm", pad, 0.11, 0.5)
    Am, F, C, G = "A2 E3 A3 C4", "F2 C3 A3 C4", "C3 G3 C4 E4", "G2 D3 B3 D4"
    Dm, E, CE = "D3 A3 D4 F4", "E2 B2 G#3 D4", "E2 C3 G3 C4"
    song = [Am, F, C, G, Am, F, G, Am]
    tune.picked(pick, 0, [Am], THREES, 0.52)
    tune.picked(pick, 1, song, THREES, 0.52)
    tune.line(keys, 1, "E5:1.5 D5:.5 C5 | A4:2 C5 | E5:1.5 D5:.5 E5 | D5:3 | E5:1.5 D5:.5 C5 | A4:2 C5 | B4 D5 B4 | A4:3", 0.64, 1.05)
    tune.picked(pick, 9, [F, CE, Dm, Am, F, C, Dm, E], THREES, 0.52)
    tune.line(keys, 9, "A4 C5 F5 | E5:2 C5 | D5:1.5 E5:.5 F5 | E5:3 | A5:2 F5 | E5:1.5 D5:.5 C5 | D5 F5 D5 | B4:3", 0.68, 1.05)
    for bar, name in enumerate("F2 E2 D2 A2 F2 C2 D2 E2".split()):
        tune.note(low, 27 + 3 * bar, name, 2.2, 0.60)
    tune.picked(pick, 17, song, THREES, 0.50)
    tune.line(keys, 17, "E5:1.5 D5:.5 C5 | A4:2 C5 | E5:1.5 D5:.5 E5 | G5:3 | E5:1.5 D5:.5 C5 | A4:2 C5 | B4 D5 B4 | A4:3", 0.62, 1.05)
    for bar, name in enumerate("A2 F2 C2 G2 A2 F2 G2 A2".split()):
        tune.note(low, 51 + 3 * bar, name, 2.2, 0.56)
    for bar, names, bars in ((9, "C4", 2), (11, "A3", 2), (13, "C4", 2), (15, "A3 D4", 1), (17, "A3 C4", 2), (19, "G3", 2), (21, "A3 C4", 2), (23, "G3 B3 D4", 1)):
        for name in names.split():
            tune.note(warm, 3 * bar, name, 3 * bars - 0.4, 0.8)
    tune.picked(pick, 25, [F], THREES, 0.46)
    tune.line(keys, 25, "C5:2 A4 | r:3", 0.50, 1.2)
    tune.rolled(keys, 78, "A2 E3 A3 B3 E4", 8, 0.42, 0.10)
    return tune


def winter():
    """Snow on the yard: spring's tune at half its pace, a felt piano in F with
    bells of ice far over it."""
    tune = Tune("winter", 63, 4, slows=(44, 53, 1.35))
    keys = tune.part("keys", piano, 0.84, 0.46)
    left = tune.part("left", piano, 0.52, 0.40)
    ice = tune.part("ice", celesta, 0.15, 0.62)
    warm = tune.part("warm", pad, 0.13, 0.55)
    F, Bb, C, Dm, Gm, Am = "F2 C3 G3 A3", "Bb2 F3 C4 D4", "C3 G3 Bb3 E4", "D3 A3 C4 F4", "G2 D3 Bb3 F4", "A2 E3 G3 C4"
    open_hand = [(0, 0, 4, 1.0), (0.5, 1, 3.5, 0.60), (1, 2, 3, 0.58), (2, 3, 2, 0.60)]
    tune.picked(left, 0, [F, Bb, F, C, Dm, Bb, Gm, F, Bb, Am, Gm], open_hand, 0.52)
    tune.line(
        keys,
        0,
        "A5:1.5 G5:.5 F5 C5 | D5:2 F5:2 | A5:1.5 G5:.5 A5 C6 | G5:3 r | A5:1.5 G5:.5 F5 D5 | D5 C5 Bb4:2 | Bb4 D5 F5 G5 | F5:3 r | D5:2 A5:2 | G5:1.5 E5:.5 C5:2 | Bb4 D5 F5:2",
        0.54,
        1.15,
    )
    for beat, name in ((3, "C7"), (6.5, "A6"), (7, "F6"), (14, "G6"), (15, "E6"), (15.5, "C6"), (22.5, "F6"), (23, "D6"), (30, "A6"), (31, "C7"), (34, "D7"), (35, "A6"), (39, "G6"), (43, "F6")):
        tune.note(ice, beat, name, 3, 0.55)
    for bar, names in ((0, "A3 C4"), (2, "G3 C4"), (4, "D4 F4"), (6, "D4 F4"), (8, "A3 C4"), (10, "Bb3 D4 F4")):
        for name in names.split():
            tune.note(warm, 4 * bar, name, 7.2 if bar < 10 else 3.6, 0.8)
    tune.line(keys, 11, "A5:1.5 G5:.5 F5:2", 0.46, 1.4)
    tune.rolled(left, 44, "F2 C3 G3 A3", 4, 0.44, 0.09)
    tune.rolled(left, 48, "F2 C3 A3 C4 F4", 7, 0.38, 0.12)
    tune.note(ice, 49, "A6", 3, 0.45)
    tune.note(ice, 50, "C7", 3, 0.40)
    return tune


def night():
    """By lantern light: a thumb piano with a long echo over held strings, in
    five notes, with more quiet in it than notes."""
    tune = Tune("night", 58, 4, slows=(44, 50, 1.25))
    thumb = tune.part("thumb", kalimba, 0.60, 0.46, echo=(1.5, 0.36, 3))
    warm = tune.part("warm", pad, 0.30, 0.5)
    low = tune.part("low", piano, 0.46, 0.42)
    chords = ["E3 B3 D4 G4", "C3 G3 B3 E4", "G3 B3 D4 A4", "D3 A3 D4 F#4", "E3 B3 D4 G4", "C3 G3 B3 E4"]
    for index, chord in enumerate(chords):
        for name in chord.split():
            tune.note(warm, 8 * index, name, 7.4, 0.62)
    for beat, name in ((0, "E2"), (8, "C2"), (16, "G2"), (24, "D2"), (32, "E2"), (40, "C2")):
        tune.note(low, beat, name, 7, 0.46)
        tune.note(low, beat + 4, {"E2": "B2", "C2": "G2", "G2": "D3", "D2": "A2"}[name], 3.5, 0.30)
    tune.line(
        thumb,
        0,
        "r:2 B4 E5 | G5:2 r:2 | r E5 D5 B4 | G4:2 r:2 | r:2 D5 G5 | A5:1.5 G5:.5 D5:2 | r F#5 E5 D5 | A4:2 r:2 | r:2 B4 E5 | G5:1.5 A5:.5 B5:2 | r G5 E5 D5 | E5:4",
        0.60,
    )
    tune.note(warm, 48, "G3", 4, 0.5)
    tune.note(warm, 48, "D4", 4, 0.5)
    tune.note(warm, 48, "B3", 4, 0.5)
    tune.note(low, 48, "G2", 6, 0.40)
    tune.note(thumb, 49, "D5", 3, 0.45)
    tune.note(thumb, 50, "G5", 3, 0.42)
    return tune


def town():
    """The square: a small waltz for an accordion, a guitar and a bass."""
    tune = Tune("town", 120, 3, slows=(102, 111, 1.4))
    tone = tune.part("tone", reed, 0.115, 0.30)
    keys = tune.part("keys", piano, 0.40, 0.30)
    pick = tune.part("pick", guitar, 0.46, 0.22)
    low = tune.part("low", bass, 0.42, 0.10)
    C, F, G7, G = ("C3", "G2", "E4 G4"), ("F2", "C3", "C4 A4"), ("G2", "D3", "B3 F4"), ("G2", "D3", "B3 D4")
    Am, Em, Dm, D7 = ("A2", "E3", "C4 E4"), ("E3", "B2", "B3 G4"), ("D3", "A2", "F4 A4"), ("D3", "A2", "C4 F#4")
    first = [C, C, F, C, F, C, G7, G, C, C, F, C, F, C, G7, C]
    second = [Am, Em, F, C, Dm, Am, D7, G]

    def oom_pah(bar, chords, vel):
        for index, (one, two, chord) in enumerate(chords):
            beat = 3 * (bar + index)
            tune.note(low, beat, one if index % 2 == 0 else two, 1.3, vel)
            for after in (1, 2):
                tune.rolled(pick, beat + after, chord, 0.8, vel * (0.62 if after == 1 else 0.52), 0.012)

    oom_pah(0, [C, C], 0.62)
    oom_pah(2, first, 0.62)
    a = "G4 C5 E5 | G5:2 E5 | A5:2 F5 | E5:3 | A4 C5 F5 | E5:2 C5 | D5 E5 D5 | B4:2 G4"
    b = "G4 C5 E5 | G5:2 E5 | A5 G5 F5 | E5:2 C5 | D5:1.5 E5:.5 F5 | E5 C5 E5 | D5 B4 D5 | C5:2 r"
    tune.line(tone, 2, a + " | " + b, 0.80, 0.94)
    oom_pah(18, second, 0.56)
    tune.line(keys, 18, "C5:2 E5 | G5:2 B4 | A4:2 C5 | E5:3 | F5:2 D5 | E5:2 C5 | D5:1.5 E5:.5 F#5 | G5:3", 0.62, 1.1)
    oom_pah(26, first[8:], 0.60)
    tune.line(tone, 26, b, 0.78, 0.94)
    tune.line(keys, 26, "r:2 G5 | E5:2 r | r C5 A4 | r G4 E4 | r:3 | r G4:2 | r F4 G4 | E4:2 r", 0.40)
    tune.note(low, 102, "C3", 2, 0.55)
    tune.rolled(pick, 103, "C4 E4 G4", 1, 0.36, 0.012)
    tune.line(tone, 34, "r G4 A4 | C5:3", 0.62, 0.95)
    tune.note(low, 105, "C2", 5, 0.55)
    tune.rolled(pick, 105, "C3 G3 C4 E4 G4", 6, 0.42, 0.06)
    return tune


TUNES = {"spring": spring, "summer": summer, "fall": fall, "winter": winter, "night": night, "town": town}

# How loud a tune is, the same for all: what an ear hears of it over the parts
# that sound, in dB under full.
LOUD = -17.5


def loudness(sound, rate):
    """The mean level an ear gives `sound`, its low notes counted less (a
    K-weighting near enough), over the stretches within 20 dB of its loudest."""
    spectrum = np.fft.rfft(sound)
    hz = np.fft.rfftfreq(len(sound), 1 / rate)
    weigh = (hz / np.sqrt(hz**2 + 90**2)) ** 2 * (1 + 0.58 * hz**2 / (hz**2 + 1500**2))
    heard = np.fft.irfft(spectrum * weigh, len(sound))
    block = int(0.4 * rate)
    power = np.array([np.mean(heard[i : i + block] ** 2) for i in range(0, max(1, len(heard) - block), block // 4)])
    return 10 * np.log10(np.mean(power[power > power.max() * 0.01]) + 1e-12)


def slower(sound):
    """At OUT_RATE, with nothing left over what it can hold."""
    size = len(sound) + -len(sound) % (RATE // 100)
    spectrum = np.fft.rfft(sound, size)
    hz = np.fft.rfftfreq(size, 1 / RATE)
    spectrum *= np.clip((7_900 - hz) / 900, 0, 1)
    short = size * OUT_RATE // RATE
    return np.fft.irfft(spectrum[: short // 2 + 1], short) * short / size


def thin(samples):
    """`samples` as bytes, 128 in the middle. What rounding one loses is given
    to the two after it, so the hiss of it falls where the ear is dull and
    leaves the 3 to 4 kHz where it is sharp."""
    out = bytearray()
    before, earlier = 0.0, 0.0
    # The sum of the errors is `error - 0.35 before + 0.81 earlier`: a dip at
    # 3.5 kHz of 16.
    for sample in (samples * 127).tolist():
        want = sample - 0.35 * before + 0.81 * earlier
        whole = round(want)
        before, earlier = whole - want, before
        out.append(min(255, max(0, whole + 128)))
    return bytes(out)


def write(path, rate, width, data):
    with wave.open(str(path), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(width)
        file.setframerate(rate)
        file.writeframes(data)


def main(args):
    full = None
    if "--full" in args:
        at = args.index("--full")
        full = Path(args[at + 1])
        full.mkdir(parents=True, exist_ok=True)
        args = args[:at] + args[at + 2 :]
    for name in args or TUNES:
        sound = TUNES[name]().play()
        sound *= 10 ** ((LOUD - loudness(sound, RATE)) / 20)
        peak = np.max(np.abs(sound))
        if peak > 0.97:
            raise SystemExit(f"{name}: peaks at {peak:.2f}")
        if full:
            write(full / f"{name}.wav", RATE, 2, np.round(sound * 32767).astype("<i2").tobytes())
        samples = thin(slower(sound))
        path = ASSETS / f"music_{name}.wav"
        write(path, OUT_RATE, 1, samples)
        packed = len(zlib.compress(path.read_bytes(), 6))
        print(f"{path.name}  {len(samples) / OUT_RATE:.1f} s  peak {peak:.2f}  {path.stat().st_size / 1e6:.2f} MB, {packed / 1e6:.2f} MB zipped")


if __name__ == "__main__":
    main(sys.argv[1:])
