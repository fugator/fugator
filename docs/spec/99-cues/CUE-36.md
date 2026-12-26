---
type: rule
id: CUE-36
title: "Ein Go, bevor es so weit ist"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`go_to` in [[99-cues]] nimmt weg, was an seiner Liste wartet; `sent_after` in [[CUE-35]] fragt erst nach allen Zeilen des Ticks"
---
# CUE-36 Ein Go, bevor es so weit ist

> Kommt vorher oder im selben Tick ein `Go` an dieselbe Liste, das einen Cue aktiv macht, entfallen sie.

Satz N36 zu F4 und P10 ([[ADR-0170]]). `:then` heißt „danach“, und wenn das Davor nicht zu Ende kommt, gibt es kein Danach. Cue 2 leert die Leinwand nach einer Blende; bei `k` = 8 geht jemand zurück zu Cue 1:

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.0833333358168602|0.0],[0.25|0.0],[0.4166666865348816|0.0],[0.0|0.0],[0.0|0.0],[0.0|0.0],[0.0|0.0],[0.0|0.0]
(Control dissolve :default 0.0 :range [0 1])
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues Main
  (Cue 1 "Sturm"    :set {dissolve 0.0})
  (Cue 2 "Auflösen" :set {dissolve 1.0} :fade 0.1 :then [(Send welt cmd (Clear))]))
[(control dissolve) (port welt n)]
;; @ 0 (Go Main)
;; @ 2 (Go Main)
;; @ 8 (Go Main :cue 1)
```

Kommt das `Go` in dem Tick, in dem es dran wäre, bei `k` = 14, entfällt es auch, ein `Go` an eine andere Liste ändert daran nichts, und ebenso wenig eines nach dem letzten Cue ([[CUE-17]]):

```fuga clean value=0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M (Cue 1 :fade 0.1 :then [(Send welt cmd (Clear))]) (Cue 2))
(port welt n)
;; @ 2 (Go M)
;; @ 14 (Go M)
```

```fuga clean value=0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,1.0,1.0
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M (Cue 1 :fade 0.1 :then [(Send welt cmd (Clear))]))
(Cues L (Cue 1))
(port welt n)
;; @ 2 (Go M)
;; @ 4 (Go L)
;; @ 14 (Go M)
```
