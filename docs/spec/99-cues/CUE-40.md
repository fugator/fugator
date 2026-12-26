---
type: rule
id: CUE-40
title: "Der Weg eines Reglers"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-40 Der Weg eines Reglers

> Kommt von ihm ein Wert `w` zwischen 0 und 1, steht der Fader von `c` auf `(lerp lo hi w)`, mit den Grenzen `lo` und `hi` seines `:range`.

Satz N40 zu F3 und P8 ([[ADR-0170]]). Antwort A der dritten Karte, „Der Wert geht zum Regler“: Er tut immer etwas, auch wenn der Wert nach einem Cue woanders steht. Nach dem Cue steht `w` auf 0.8, der Regler rückt bei `k` = 6 auf 0.55:

```fuga clean value=0.0,0.0,0.800000011920929,0.800000011920929,0.550000011920929,0.550000011920929
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.8}))
(Bindings Desk (Bind (midi-cc 1) w))
(control w)
;; @ 2 (Go M)
;; @ 6 Desk (midi-cc 1) 0.55
```

Dass es nicht springt, sagt `:slew` am Control ([[SRC-14]]):

```fuga clean value=0.0,0.0,0.0833333358168602,0.15000000596046448
(Control w :default 0.0 :range [0 1] :slew 0.2)
(Bindings Desk (Bind (midi-cc 1) w))
(control w)
;; @ 2 Desk (midi-cc 1) 0.15
```

Der Weg des Reglers geht von der unteren zur oberen Grenze, wie bei `schwung` in SZ-17:

```fuga clean value=0.0,-0.30000001192092896,0.15000000596046448,0.30000001192092896,0.30000001192092896
(Control schwung :default 0.0 :range [-0.3 0.3])
(Bindings Desk (Bind (midi-cc 1) schwung))
(control schwung)
;; @ 0 Desk (midi-cc 1) 0
;; @ 2 Desk (midi-cc 1) 0.75
;; @ 4 Desk (midi-cc 1) 1
```

## Modell

```python
def turned_to(islands, name, w, k):
    """A control of the desk at w moves the fader of the control bound to it."""
    bounds = bounds_of(option(read_parts(declared_control(islands, name), 1)[1], ':range'))
    lo, hi = (finite_or_none(islands, bound, k) for bound in bounds)
    if lo is not None and hi is not None:                 # CUE-62
        by_hand(islands, name, k, MIX[0](lo, hi, w))
```
