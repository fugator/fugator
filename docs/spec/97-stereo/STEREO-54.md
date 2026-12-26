---
type: rule
id: STEREO-54
title: "Eine Stelle gleitet"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-54 Eine Stelle gleitet

> An einem `Audio` gehen die Faktoren vom vorigen Tick zu diesem in einer geraden Linie über.

Satz N54 zu P10 ([[ADR-0161]]), wie eine Lautstärke ([[FILE-23]]). Ein Ton mit einem Kanal und dem Wert 1.0 wandert in einem Tick von ganz links nach ganz rechts; nach der Hälfte seiner Samples spielt jede Seite 0.5, nicht 0.71:

```pycon
>>> [str(moving((1.0,), (-1.0,), (1.0,), k, 800)) for k in (0, 400)], str(voice_played((1.0,), (0.0,)))
(['(1.0 0.0)', '(0.5 0.5)'], '(0.7071067690849304 0.7071067690849304)')
```

Mit zwei Kanälen gleiten alle vier Faktoren. Links ist 0.5, rechts 0.25, und es geht von ganz links in die Mitte:

```pycon
>>> str(moving((0.5, 0.25), (-1.0,), (0.0,), 400, 800))
'(0.625 0.125)'
```

Im ersten Tick einer Stimme ist der Ton still ([[FILE-10]]); da gibt es nichts zu gleiten.

## Modell

```python
def through(channels, places):
    """For each channel of a sound the two factors with which it plays after all its pans, the inner first."""
    if not places:
        return without_pan(channels)                                                                    # STEREO-62
    return [voice_played(f, places[1:]).components for f in factors(channels, places[0])]


def moving(channels, before, now_, k, samples):
    """The k-th of the samples that lie in a tick, where the places of the pans of a voice go from before to now_."""
    pairs = zip(through(len(channels), before), through(len(channels), now_))
    return side_by_side(channels, [tuple(gliding(a, b, k, samples) for a, b in zip(old, new)) for old, new in pairs])
```
