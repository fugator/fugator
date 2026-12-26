---
type: rule
id: CUE-37
title: "Übersprungene Cues"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`go_to` in [[99-cues]] liest nur die Aktionen des Cues, den es aktiv macht"
---
# CUE-37 Übersprungene Cues

> Ein `Go` löst nur die Aktionen des Cues aus, den es aktiv macht.

Satz N37 zu W4, aus B2 ([[ADR-0170]]): „Aktionen werden nur durch ein Bedien-Event scharf“. Wer über einen Cue springt, bekommt seine Werte ([[CUE-20]]), aber nicht seine Aktionen; sonst schaltete ein Sprung ans Ende den Projektor an und aus.

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.5|0.0],[0.5|0.0]
(Control w :default 0.0 :range [0 1])
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M
  (Cue 1 :do [(Send welt cmd (Clear))])
  (Cue 2 :set {w 0.5} :do [(Send welt cmd (Clear))] :then [(Send welt cmd (Clear))])
  (Cue 3))
[(control w) (port welt n)]
;; @ 2 (Go M :cue 3)
```
