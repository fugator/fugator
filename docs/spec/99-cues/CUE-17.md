---
type: rule
id: CUE-17
title: "Go nach dem letzten Cue"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`next_cue` in [[CUE-15]] findet hinter dem letzten keinen, und `go_to` in [[99-cues]] tut dann nichts"
---
# CUE-17 Go nach dem letzten Cue

> Ist der letzte Cue aktiv, tut `(Go l)` nichts.

Satz N17 zu F9 ([[ADR-0170]]). Eine Show hat ein Ende, und ein Druck zu viel soll es nicht verderben. Von vorn geht es mit `(Go M :cue 1)`:

```fuga clean value=0.0,0.25,0.5,0.5,0.5,0.25,0.25
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.25}) (Cue 2 :set {w 0.5}))
(control w)
;; @ 0 (Go M)
;; @ 2 (Go M)
;; @ 4 (Go M)
;; @ 8 (Go M :cue 1)
```

Eine Liste ohne Cues hat keinen ersten:

```fuga clean value=0.5,0.5
(Control w :default 0.5 :range [0 1])
(Cues M)
(Cues L :update-fade 0.1)
(Bindings Desk (Bind (key :space) (Go M)) (Bind (key :a) (Go L)))
(control w)
;; @ 0 Desk (key :space)
;; @ 0 Desk (key :a)
```

Auch seine Aktionen gehen nicht noch einmal hinaus, und was hinter `:then` wartet, wartet weiter ([[CUE-36]]):

```fuga clean value=0.0,1.0,1.0,1.0
(Control w :default 0.0 :range [0 1])
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M (Cue 1 :set {w 0.5} :fade 0.05 :do [(Send welt cmd (Clear))] :then [(Send welt cmd (Clear))]))
(port welt n)
;; @ 0 (Go M)
;; @ 2 (Go M)
```
