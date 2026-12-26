---
type: rule
id: CUE-27
title: "Ein Enum blendet mit"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-27 Ein Enum blendet mit

> Ein Enum-Control im Übergang liefert die Gewichte seiner Fälle, mit derselben Dauer wie die Zahlen daneben.

Satz N27 zu W2, aus W9 ([[ADR-0170]]). So blendet in SZ-01 ein Cue mit `:fade 2.0` das Intro in zwei Sekunden in den Drop. Hier sind es 0.1 s; jeder Zweig gibt eine Ecke, also zeigt der Wert die Gewichte von Intro, Drop und Break:

```fuga clean value=[1.0|0.0|0.0],[1.0|0.0|0.0],[0.9166666865348816|0.0833333358168602|0.0],[0.75|0.25|0.0],[0.5833333134651184|0.4166666865348816|0.0],[0.4166666865348816|0.5833333134651184|0.0],[0.25|0.75|0.0],[0.08333331346511841|0.9166666865348816|0.0],[0.0|1.0|0.0],[0.0|1.0|0.0]
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Cues Abend
  (Cue 1 "Intro" :set {szene (Intro)})
  (Cue 2 "Drop"  :set {szene (Drop)} :fade 0.1)
  (Cue 3 "Break" :set {szene (Break)} :fade 0.05))
(let [g (xfade (control szene) ((Intro) (vec3 1.0 0.0 0.0)) ((Drop) (vec3 0.0 1.0 0.0)) ((Break) (vec3 0.0 0.0 1.0)))] [g.x g.y g.z])
;; @ 0 (Go Abend)
;; @ 2 (Go Abend)
```

Eine Zahl daneben braucht genauso lang:

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.0833333358168602|0.08333331346511841],[0.25|0.25],[0.4166666865348816|0.4166666865348816],[0.5833333134651184|0.5833333134651184],[0.75|0.75],[0.9166666865348816|0.9166666865348816],[1.0|1.0]
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {szene (Drop) w 1.0} :fade 0.1))
[(control w) (xfade (control szene) ((Drop) 1.0) (_ 0.0))]
;; @ 2 (Go M)
```

Jede andere Hand an dem Control beendet den Übergang wie bei einem Wert ([[CUE-32]]):

```fuga clean value=[1.0|0.0|0.0],[0.9166666865348816|0.0833333358168602|0.0],[0.75|0.25|0.0],[0.5833333134651184|0.4166666865348816|0.0],[0.0|0.0|1.0],[0.0|0.0|1.0]
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Cues Abend
  (Cue 1 "Intro" :set {szene (Intro)})
  (Cue 2 "Drop"  :set {szene (Drop)} :fade 0.1)
  (Cue 3 "Break" :set {szene (Break)} :fade 0.05))
(let [g (xfade (control szene) ((Intro) (vec3 1.0 0.0 0.0)) ((Drop) (vec3 0.0 1.0 0.0)) ((Break) (vec3 0.0 0.0 1.0)))] [g.x g.y g.z])
;; @ 0 (Go Abend :cue 2)
;; @ 6 szene (Break)
```

## Modell

```python
def weights_sent(islands):
    """What show sends of the weights: for each control the (value, weight) of its cases in the order of the enum (FADE-29),
    where they changed."""
    order, sent = case_order(islands.trees), []
    for name, cases in islands.desk.weights.items():
        port, weights = (name, WEIGHTS), tuple(cases[case] for case in sorted(cases, key=lambda case: order[('case', case)]))
        before = islands.letters.get(('show', port))
        if before is None or before[-1].value != weights:
            sent.append((port, weights))
    return sent
```
