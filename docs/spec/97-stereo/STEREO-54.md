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
>>> [str(moving((1.0,), -1.0, 1.0, k, 800)) for k in (0, 400)], str(voice_played((1.0,), (0.0,)))
(['(1.0 0.0)', '(0.5 0.5)'], '(0.7071067690849304 0.7071067690849304)')
```

Mit zwei Kanälen gleiten alle vier Faktoren. Links ist 0.5, rechts 0.25, und es geht von ganz links in die Mitte:

```pycon
>>> str(moving((0.5, 0.25), -1.0, 0.0, 400, 800))
'(0.625 0.125)'
```

Im ersten Tick einer Stimme ist der Ton still ([[FILE-10]]); da gibt es nichts zu gleiten.

## Modell

```python
def moving(channels, before, now_, k, samples):
    """The k-th of the samples that lie in a tick, where a pan goes from before to now_; None where there is no pan (STEREO-62)."""
    pairs = zip(factors(len(channels), before), factors(len(channels), now_))
    return side_by_side(channels, [tuple(gliding(a, b, k, samples) for a, b in zip(old, new)) for old, new in pairs])
```
