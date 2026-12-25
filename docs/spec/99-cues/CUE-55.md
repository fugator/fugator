---
type: rule
id: CUE-55
title: "Go nach einem gelöschten Cue"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`next_cue` in [[CUE-15]] sucht dann unter den Cues, die `Stand.after` in [[99-cues]] sich aus der alten Fassung merkt"
---
# CUE-55 Go nach einem gelöschten Cue

> `(Go l)` macht dann den ersten Cue aktiv, der in der alten Fassung auf ihn folgte und noch da ist.

Satz N55 zu F10 ([[ADR-0170]]). Cue 2 steht und verschwindet mit Cue 3; das nächste `Go` ist Cue 4. Fehlt auch der, geschieht nichts, wie nach dem letzten Cue ([[CUE-17]]):

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues M (Cue 1 :set {w 0.1}) (Cue 2 :set {w 0.2}) (Cue 3 :set {w 0.3}) (Cue 4 :set {w 0.4}))
... (control w)
... ;; @ 0 (Go M :cue 2)
... ;; @ 8 (Go M)'''
>>> [round(x, 3) for x in over_swaps(text, 7, 2, text.replace('(Cue 2 :set {w 0.2}) (Cue 3 :set {w 0.3}) ', ''))]
[0.0, 0.2, 0.2, 0.2, 0.2, 0.4, 0.4]
>>> [round(x, 3) for x in over_swaps(text, 7, 2, text.replace('(Cue 2 :set {w 0.2}) (Cue 3 :set {w 0.3}) (Cue 4 :set {w 0.4})', ''))]
[0.0, 0.2, 0.2, 0.2, 0.2, 0.2, 0.2]
```
