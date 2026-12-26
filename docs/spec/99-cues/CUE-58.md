---
type: rule
id: CUE-58
title: "Mehreres in einem Tick"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`desk_sends` in [[99-cues]] geht die Zeilen eines Ticks in ihrer Folge durch"
---
# CUE-58 Mehreres in einem Tick

> Was in einem Tick von `show` ankommt, gilt in der Folge, in der es ankam.

Satz N58 zu P10 ([[ADR-0170]]). Zwei Drucke in einem Tick sind zwei Cues, und Hand und Cue gelten in der Folge, in der sie kamen:

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.5|0.75],[0.5|0.75]
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.25 h 0.25}) (Cue 2 :set {w 0.5}))
[(control w) (control h)]
;; @ 2 w 0.75
;; @ 2 (Go M)
;; @ 2 h 0.75
;; @ 2 (Go M)
```
