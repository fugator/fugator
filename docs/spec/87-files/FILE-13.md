---
type: rule
id: FILE-13
title: "Vor dem Anfang und nach dem Ende still"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-13 Vor dem Anfang und nach dem Ende still

> Ohne `:loop true` ist ein Ton vor seinem Anfang und nach seinem Ende still.

Satz N13 zu F2 ([[ADR-0133]]). Zu Karte 2: Das Bild bleibt stehen, der Ton nicht. `place_in` gibt die Stelle in einem Ton von 4 s, hier in Sekunden:

```pycon
>>> musik = medium('Sound')(read('(Sound :duration 4.0)')[0])
>>> [place_in(musik, t * SECOND, False) for t in (-1, 4, 9)], place_in(musik, 0, False)
([None, None, None], 0)
>>> [place_in(musik, t * SECOND, True) // SECOND for t in (-1, 3, 4, 9)]
[3, 3, 0, 1]
```

## Modell

```python
def place_in(content, t, loop):
    """The place in a film or a sound at the time t since its beginning; None where it is silent."""
    if loop:
        return t % content.duration                               # FILE-05
    return t if 0 <= t < content.duration else None
```
