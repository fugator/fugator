---
type: rule
id: CUE-16
title: "Go auf einen Cue"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`next_cue` in [[CUE-15]] nimmt den genannten Cue; `go_to` in [[99-cues]] fragt nicht, welcher aktiv ist"
---
# CUE-16 Go auf einen Cue

> `(Go l :cue k)` macht den Cue `k` aktiv, auch wenn er es schon ist.

Satz N16 ([[ADR-0170]]). Der Cue 2 steht mit 0.75, von Hand geht `w` auf 0.25; dasselbe `Go` noch einmal holt den Wert zurück, und seine Aktion geht noch einmal hinaus:

```fuga clean value=[0.0|0.0],[0.75|1.0],[0.75|1.0],[0.25|1.0],[0.25|1.0],[0.75|2.0],[0.75|2.0]
(Control w :default 0.0 :range [0 1])
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M (Cue 1 :set {w 0.5}) (Cue 2 :set {w 0.75} :do [(Send welt cmd (Clear))]))
[(control w) (port welt n)]
;; @ 0 (Go M :cue 2)
;; @ 4 w 0.25
;; @ 8 (Go M :cue 2)
```
