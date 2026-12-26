---
type: rule
id: CUE-47
title: "Panic und was noch wartet"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`panic` in [[CUE-46]] leert `waiting`"
---
# CUE-47 Panic und was noch wartet

> Was hinter `:then` wartet, wenn Panic angeht, entfällt.

Satz N47 zu F5 ([[ADR-0170]]). Cue 1 leert die Leinwand bei `k` = 14; bei `k` = 8 kommt Panic, und sie bleibt voll, auch wenn es wieder ausgeht:

```fuga clean value=0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M (Cue 1 :fade 0.1 :then [(Send welt cmd (Clear))]))
(port welt n)
;; @ 2 (Go M)
;; @ 8 (Panic)
;; @ 10 (Panic)
```
