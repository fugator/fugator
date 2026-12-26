---
type: rule
id: CUE-28
title: "Wie die Gewichte gehen"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-28 Wie die Gewichte gehen

> In der Blende geht das Gewicht des neuen Falls von seinem Wert beim `Go` gleichmäßig auf 1 und jedes andere auf 0.

Satz N28 zu W2 ([[ADR-0170]]). Ein Go mitten in der Blende geht von den Gewichten aus, die gerade gelten: Der Drop hat bei `k` = 8 erst 0.5, und in einer Zwanzigstelsekunde geben er und das Intro alles an den Break ab. Ein Fall mit dem Gewicht 0 gehört nicht mehr dazu ([[FADE-33]]); sein Zweig steht.

```fuga clean value=[1.0|0.0|0.0],[1.0|0.0|0.0],[0.9166666865348816|0.0833333358168602|0.0],[0.75|0.25|0.0],[0.5833333134651184|0.4166666865348816|0.0],[0.4166666567325592|0.4166666567325592|0.1666666716337204],[0.25|0.25|0.5],[0.08333331346511841|0.08333331346511841|0.8333333730697632],[0.0|0.0|1.0],[0.0|0.0|1.0]
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Cues Abend
  (Cue 1 "Intro" :set {szene (Intro)})
  (Cue 2 "Drop"  :set {szene (Drop)} :fade 0.1)
  (Cue 3 "Break" :set {szene (Break)} :fade 0.05))
(let [g (xfade (control szene) ((Intro) (vec3 1.0 0.0 0.0)) ((Drop) (vec3 0.0 1.0 0.0)) ((Break) (vec3 0.0 0.0 1.0)))] [g.x g.y g.z])
;; @ 0 (Go Abend)
;; @ 2 (Go Abend)
;; @ 8 (Go Abend)
```

Kommt ein Fall zurück, bevor er ganz weg war, geht er von seinem Gewicht aus:

```fuga clean value=[1.0|0.0|0.0],[1.0|0.0|0.0],[0.9166666865348816|0.0833333358168602|0.0],[0.75|0.25|0.0],[0.5833333134651184|0.4166666865348816|0.0],[0.5833333730697632|0.4166666567325592|0.0],[0.75|0.25|0.0],[0.9166666865348816|0.08333331346511841|0.0],[1.0|0.0|0.0]
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Cues M (Cue 1 :set {szene (Drop)} :fade 0.1) (Cue 2 :set {szene (Intro)} :fade 0.05))
(let [g (xfade (control szene) ((Intro) (vec3 1.0 0.0 0.0)) ((Drop) (vec3 0.0 1.0 0.0)) ((Break) (vec3 0.0 0.0 1.0)))] [g.x g.y g.z])
;; @ 2 (Go M)
;; @ 8 (Go M)
```

## Modell

```python
def weights_at(blend, share):
    """{case: (value, weight)} of an enum when this share of its way is over; a case without weight is gone."""
    goal, before = blend.goal.name, {blend.goal.name: (blend.goal, 0.0), **blend.start}
    cases = {case: (blend.goal if case == goal else value, MIX[0](w, float(case == goal), share)) for case, (value, w) in before.items()}
    return {case: (value, w) for case, (value, w) in cases.items() if w > 0.0}
```
