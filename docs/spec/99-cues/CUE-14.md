---
type: rule
id: CUE-14
title: "Vor dem ersten Go"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "ein `Stand` in [[99-cues]] beginnt ohne Cue, und `next_cue` in [[CUE-15]] nimmt dann den ersten"
---
# CUE-14 Vor dem ersten Go

> Vor dem ersten `Go` einer Liste ist keiner ihrer Cues aktiv.

Satz N14 zu F1 ([[ADR-0170]]). Antwort A der ersten Karte zu den Cues, „Erst nach dem ersten Go“: Jedes Control steht auf seinem `:default`, und das erste `Go` ist Cue 1. So laufen auch dessen Aktionen. Hier drückt jemand bei `k` = 2 zum ersten Mal:

```fuga clean value=0.0,0.0,0.25,0.25
(Control wobble :default 0.0 :range [0 1])
(Cues Main
  (Cue 1 "Einlass" :set {wobble 0.25})
  (Cue 2 "Sturm"   :set {wobble 0.75}))
(control wobble)
;; @ 2 (Go Main)
```
