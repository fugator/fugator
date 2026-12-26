---
type: rule
id: CUE-46
title: "Panic geht an"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-46 Panic geht an

> Ist Panic aus, schaltet `(Panic)` es an, und jeder Fader bleibt stehen, wo er steht.

Satz N46 zu F5 ([[ADR-0170]]). `w` ist auf dem Weg nach 1.0 und bleibt bei `k` = 8 auf 0.5 stehen, ein Enum mit den Gewichten, die es hat:

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.0833333358168602|0.08333331346511841],[0.25|0.25],[0.4166666865348816|0.4166666865348816],[0.5|0.5],[0.5|0.5],[0.5|0.5]
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 1.0 szene (Drop)} :fade 0.1))
[(control w) (xfade (control szene) ((Drop) 1.0) (_ 0.0))]
;; @ 2 (Go M)
;; @ 8 (Panic)
```

Am Pult ist es eine Taste, wie Escape in SZ-16:

```fuga clean value=0.0,0.0,0.0833333358168602,0.25,0.4166666865348816,0.5,0.5,0.5
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 1.0} :fade 0.1))
(Bindings Desk (Bind (key :space) (Go M)) (Bind (key :escape) (Panic)))
(control w)
;; @ 2 Desk (key :space)
;; @ 8 Desk (key :escape)
```

`(Panic)` geht auch, wo es keine Cues gibt:

```fuga clean value=0.0,0.5,0.5,0.5
(Control w :default 0.0 :range [0 1])
(control w)
;; @ 0 w 0.5
;; @ 2 (Panic)
```

## Modell

```python
def panic(islands, k):
    """Panic goes on, and nothing moves or waits any more, or it goes off."""
    desk = islands.desk
    if not goes_dark(desk.panics):
        desk.blends.clear()
        desk.waiting.clear()                              # CUE-47
    desk.panics.append(SHOW.time(k))
    return []


def goes_dark(panics):
    """Is Panic on after it went on and off at these times?"""
    return len(panics) % 2 == 1
```
