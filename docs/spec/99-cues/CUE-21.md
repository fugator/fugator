---
type: rule
id: CUE-21
title: "Was ein Go bewegt"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-21 Was ein Go bewegt

> Ein `Go` bewegt jedes Control, das der neue Cue selbst setzt oder dessen Wert im Stand jetzt ein anderer ist oder von einem anderen Cue kommt als vorher.

Satz N21 zu W1 ([[ADR-0170]]). Hat die Hand `w` verstellt und setzt der nächste Cue es nicht, bleibt es, wo sie es ließ:

```fuga clean value=[0.0|0.0],[0.25|0.0],[0.6000000238418579|0.0],[0.6000000238418579|0.5],[0.6000000238418579|0.5]
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.25}) (Cue 2 :set {h 0.5}))
[(control w) (control h)]
;; @ 0 (Go M)
;; @ 2 w 0.6
;; @ 4 (Go M)
```

Geht der Sprung über einen Cue, der es setzt, gilt dessen Wert, auch wenn es derselbe ist, wie er ihn vorher hatte:

```fuga clean value=[0.0|0.0],[0.25|0.0],[0.6000000238418579|0.0],[0.25|0.5],[0.25|0.5]
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.25}) (Cue 2 :set {w 0.25}) (Cue 3 :set {h 0.5}))
[(control w) (control h)]
;; @ 0 (Go M)
;; @ 2 w 0.6
;; @ 4 (Go M :cue 3)
```

Setzt der neue Cue selbst, was schon galt, bewegt er es ebenso:

```fuga clean value=0.0,0.25,0.6000000238418579,0.25,0.25
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.25}))
(control w)
;; @ 0 (Go M)
;; @ 2 w 0.6
;; @ 4 (Go M :cue 1)
```

Ein anderer Wert vom selben Cue kommt nur nach einem Swap vor, der den aktiven Cue löscht: Der Swap bewegt dann nichts ([[CUE-54]]), und das nächste `Go` holt es nach. Hier verschwindet Cue 2, und Cue 1 bekommt für `w` einen neuen Wert:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Control h :default 0.0 :range [0 1])
... (Cues M (Cue 1 :set {w 0.25 h 1.0}) (Cue 2) (Cue 3))
... [(control w) (control h)]
... ;; @ 0 (Go M :cue 2)
... ;; @ 2 h 0.5
... ;; @ 8 (Go M)'''
>>> [str(v) for v in over_swaps(text, 6, 2, text.replace('w 0.25', 'w 0.75').replace(' (Cue 2)', ''))]
['[0.0|0.0]', '[0.25|1.0]', '[0.25|0.5]', '[0.25|0.5]', '[0.25|0.5]', '[0.75|0.5]']
```

## Modell

```python
def moved_by(islands, name, before, k):
    """{control: its goal} for each control that the Go to the cue that is now active in this list moves."""
    now = islands.desk.stands[name]
    goals = {c: value for c, (by, value) in now.values.items()
             if by == now.cue or c not in before.values or before.values[c][0] != by or not same_value(before.values[c][1], value)}
    return {**goals, **let_go(islands, name, before, k)}
```
