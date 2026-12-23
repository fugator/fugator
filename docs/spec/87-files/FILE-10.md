---
type: rule
id: FILE-10
title: "Ein Ton wartet auf seine Zeit"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-10 Ein Ton wartet auf seine Zeit

> Im ersten Tick einer Stimme, und wenn `t` dasselbe ist wie im vorigen Tick, ist der Ton still und wartet an der Stelle `t`.

Satz N10 zu P9 ([[ADR-0133]]). Zu P9. Darum verliert ein Ton nichts von seinem Anfang, wenn seine Zeit losläuft. `followed` bekommt je Tick, der die Stimme ausgibt, wann er liegt und welche Zeit `t` das Programm nennt, und sagt, was der Host tut und an welcher Stelle; hier in Ticks zu 1/60 s:

```pycon
>>> followed([(0, 0), (1, 0), (2, 0), (3, 1), (4, 2)])
[('wartet', 0), ('wartet', 0), ('wartet', 0), ('spielt', 0), ('spielt', 1)]
```

Hält das Programm die Zeit an, wartet der Ton an dieser Stelle:

```pycon
>>> followed([(0, 10), (1, 11), (2, 11), (3, 12)])
[('wartet', 10), ('spielt', 10), ('wartet', 11), ('spielt', 11)]
```

## Modell

```python
def followed(ticks, near=2.4):
    """What the host does with a voice in each tick that gives it: ('wartet', 'spielt' or 'springt', the place in the
    sound where the tick finds it). ticks: (when the tick lies, the time t it names), both in ticks of 1/60 second, of
    which 40 ms are 2.4 (FILE-08, FILE-09)."""
    out = []
    for k, (when, t) in enumerate(ticks):
        if k == 0 or t == ticks[k - 1][1]:
            out.append(('wartet', t))
            continue
        how, place = out[-1]
        place += 0 if how == 'wartet' else when - ticks[k - 1][0]
        out.append(('spielt', place) if abs(place - t) <= near else ('springt', t))
    return out
```
