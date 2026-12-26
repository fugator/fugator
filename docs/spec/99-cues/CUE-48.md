---
type: rule
id: CUE-48
title: "Panic geht aus"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`panic` in [[CUE-46]] schreibt dann nur die Zeit"
---
# CUE-48 Panic geht aus

> Ist Panic an, schaltet `(Panic)` es aus und ändert sonst nichts.

Satz N48 zu F5 ([[ADR-0170]]). Wer im Dunkeln den richtigen Cue holt, macht mitten in dessen Blende wieder auf, und sie läuft weiter:

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.0833333358168602|0.0],[0.25|0.0],[0.4166666865348816|0.0],[0.5833333134651184|0.0],[0.75|0.0],[0.9166666865348816|0.0],[1.0|1.0],[1.0|1.0]
(Control w :default 0.0 :range [0 1])
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M (Cue 1 :set {w 1.0} :fade 0.1 :then [(Send welt cmd (Clear))]))
[(control w) (port welt n)]
;; @ 0 (Panic)
;; @ 2 (Go M)
;; @ 8 (Panic)
```
