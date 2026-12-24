---
type: rule
id: STEREO-48
title: "Ein Kanal zwischen zwei Boxen"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-48 Ein Kanal zwischen zwei Boxen

> Eine Stimme mit einem Kanal spielt `pan` links mal cos((p + 1)·π/4) und rechts mal sin((p + 1)·π/4).

Satz N48 zu Karte 4, Antwort A ([[ADR-0161]]). `factors` gibt zu jedem Kanal eines Tons, womit `pan` ihn links und womit rechts spielt. Die Quadrate beider Faktoren sind zusammen 1; darum schwillt ein Tropfen nicht an, der von links nach rechts wandert:

```pycon
>>> [factors(1, p) for p in (-1.0, 0.0, 0.5, 1.0)]
[[(1.0, 0.0)], [(0.7071067690849304, 0.7071067690849304)], [(0.3826834261417389, 0.9238795042037964)], [(0.0, 1.0)]]
```

In der Mitte ist er damit um 3 dB leiser als ohne `pan`, denn ohne steht er auf beiden Boxen in voller Lautstärke ([[DEVICE-77]]):

```pycon
>>> played(0.5, 2), str(voice_played((0.5,), (0.0,)))
([0.5, 0.5], '(0.3535533845424652 0.3535533845424652)')
```

## Modell

```python
def factors(channels, p):
    """For each channel of a sound the two factors with which a pan at p plays it: (left, right); p None: no pan."""
    if p is None:
        return without_pan(channels)
    return [on_the_circle(on_the_line(p), 1, 4)] if channels == 1 else stereo_factors(on_the_line(p))


def side_by_side(channels, by):
    """A sample from its channels, each played with its two factors, every product and every sum rounded on its own."""
    return Stereo(tuple(functools.reduce(BASE['+'], [BASE['*'](x, f[side]) for x, f in zip(channels, by)]) for side in (0, 1)))


def voice_played(channels, places):
    """For the examples: the sample that the two loudspeakers play for a sample of a file with these channels, after each pan (STEREO-51)."""
    for p in places:
        channels = side_by_side(channels, factors(len(channels), p)).components
    return Stereo(channels)
```
