---
type: rule
id: ANIM-08
title: "Das Stück zur Zeit"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-08 Das Stück zur Zeit

> x liegt im ersten Stück, für dessen Anker a und d a.t ≤ x < d.t gilt.

Satz N30 ([[ADR-0105]], F6, P14). Ein Anker gehört zum Stück, das an ihm beginnt; liegen zwei Stücke über derselben Zeit, gilt das erste ([[ANIM-15]]). Hier laufen das erste und das dritte Stück von 0 s bis 2 s, das erste zu 1.0, das dritte zu 2.0, das zweite von 2 s zurück zu 0 s; zu 1 s gilt das erste:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> at = lambda keys, x: first_value(wert + f'(match (anim-at (anim (list {keys})) (seconds {x})) ((Some k) k.v) (_ -1.0))')
>>> doppelt = '(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 2) :v 1.0) (Wert :t (seconds 2) :v 1.0) (Wert :t (seconds 2) :v 1.0) (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 2) :v 2.0) (Wert :t (seconds 2) :v 2.0)'
>>> at(doppelt, 1)
'0.5'
```

## Modell

```python
def piece_at(a, x):
    """The first piece whose anchors a and d have a.t <= x < d.t; None where there is none."""
    return next((p for p in anim_pieces(a) if key_time(p[0]) <= x < key_time(p[3])), None)
```
