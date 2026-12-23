---
type: rule
id: FILE-63
title: "Eine halbe Sekunde Ruhe"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-63 Eine halbe Sekunde Ruhe

> Einen neuen Inhalt nimmt der Host, wenn sich die Datei oder der Ordner eine halbe Sekunde lang nicht geändert hat.

Satz N63 zu P15 ([[ADR-0133]]). So sieht das Programm keine halb kopierte Datei. Dauert das Kopieren 1,5 s, gilt der Inhalt nach 2 s. `taken` rechnet in Millisekunden: wann sich die Datei ändert, und welche Fassung sich lesen lässt; es gibt, wann der Host die wievielte nimmt.

```pycon
>>> taken([0])
[(500, 0)]
>>> taken(range(0, 1501, 100))
[(2000, 15)]
>>> taken([0, 499, 998, 1500])
[(1498, 2), (2000, 3)]
```

Eine Fassung, die sich nicht lesen lässt, nimmt er nicht ([[FILE-44]]):

```pycon
>>> taken([0, 800], readable=[1])
[(1300, 1)]
```

Alles, was in dieser Zeit in einem Ordner dazukommt, erscheint in einem Tick.

```pycon
>>> taken(range(0, 2401, 400)), taken([0, 300, 1100])
([(2000, 5), (2400, 6)], [(800, 1), (1600, 2)])
```

## Modell

```python
def taken(changes, readable=None):
    """(when, which) for each content that the host takes of a file or a folder that changes at these times, in milliseconds."""
    changes, out, first = list(changes), [], None
    for n, at in enumerate(changes):
        first = at if n == 0 or at - changes[n - 1] >= PAUSE else first     # when the row of changes without a pause began
        if readable is not None and n not in readable:
            continue
        if at - first >= LONG:                                              # FILE-64
            out.append((at, n))
        elif n + 1 == len(changes) or changes[n + 1] - at >= PAUSE:
            out.append((at + PAUSE, n))
    return out


PAUSE, LONG = 500, 2000
```
