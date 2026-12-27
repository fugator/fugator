---
type: rule
id: CUE-20
title: "Der Stand an einem Cue"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-20 Der Stand an einem Cue

> Der Stand einer Liste an einem Cue hat für jedes Control, das er oder ein Cue vor ihm setzt, den Wert des letzten davon.

Satz N20 zu W1, aus B2 ([[ADR-0170]]): „Der Beitrag eines Stacks ist der getrackte Stand am aktiven Cue“. Ein Cue schreibt nur, was sich ändert. Springt man gleich zu Cue 3, ist es, als wären 1 und 2 gespielt: `w` kommt aus Cue 2, `h` aus Cue 1, `g` aus Cue 3.

```fuga clean value=[0.0|0.0|0.0],[0.0|0.0|0.0],[0.75|0.5|1.0],[0.75|0.5|1.0]
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Control g :default 0.0)
(Cues M
  (Cue 1 :set {w 0.25 h 0.5})
  (Cue 2 :set {w 0.75})
  (Cue 3 :set {g 1.0})
  (Cue 4 :set {w 1.0 h 1.0 g 0.0}))
[(control w) (control h) (control g)]
;; @ 2 (Go M :cue 3)
```

## Modell

```python
def stand_at(islands, tree, cue, k):
    """The Stand of a list at a cue."""
    cues, values = cues_of(tree), {}
    here = [c.key for c in cues].index(cue.key)
    for earlier in cues[:here + 1]:
        values.update({name: (earlier.key, finite_or_none(islands, value, k)) for name, value in set_by(earlier, islands.trees).items()})
    return Stand(cue.key, tuple(c.key for c in cues[here + 1:]), values)
```
