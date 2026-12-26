---
type: rule
id: CUE-34
title: "Was hinter :do steht"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`go_to` in [[99-cues]] führt die Aktionen hinter `:do` gleich aus"
---
# CUE-34 Was hinter :do steht

> Die Aktionen hinter `:do` geschehen im Tick des `Go`.

Satz N34 zu P6 ([[ADR-0170]]). Nicht erst, wenn die Blende um ist:

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.1666666716337204|1.0],[0.5|1.0]
(Control w :default 0.0 :range [0 1])
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M (Cue 1 :set {w 1.0} :fade 0.05 :do [(Send welt cmd (Clear))]))
[(control w) (port welt n)]
;; @ 2 (Go M)
```
