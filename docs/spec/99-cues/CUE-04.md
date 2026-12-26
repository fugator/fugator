---
type: rule
id: CUE-04
title: "Die Reihenfolge der Cues"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`cues_of` in [[99-cues]] gibt die Cues in der Folge des Texts, und `next_cue` in [[CUE-15]] geht nach ihr"
---
# CUE-04 Die Reihenfolge der Cues

> Die Reihenfolge der Cues ist die im Text.

Satz N4, aus B2 ([[ADR-0170]]). Nicht nach der Zahl: Hier kommt `12.5` vor `3`.

```fuga clean value=0.0,0.0,0.25,0.5,0.5
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 12.5 :set {w 0.25}) (Cue 3 :set {w 0.5}))
(control w)
;; @ 2 (Go M)
;; @ 4 (Go M)
```
