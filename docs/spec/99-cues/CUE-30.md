---
type: rule
id: CUE-30
title: "Der einfache Wert"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`control_read` in [[CUE-29]] gibt die Gewichte nur dem `xfade`; der Fader eines Enums steht ab dem `Go` auf dem neuen Wert (`bring` in [[CUE-25]])"
---
# CUE-30 Der einfache Wert

> Überall sonst ist ein Enum-Control in der Blende ab dem `Go` der neue Wert.

Satz N30 zu F7 ([[ADR-0170]]). Man drückt, und es geschieht etwas: Ein Ton, der an der Szene hängt, kommt mit dem Bild, das hereinblendet.

```fuga clean value=0,0,1,1
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Cues Abend
  (Cue 1 "Intro" :set {szene (Intro)})
  (Cue 2 "Drop"  :set {szene (Drop)} :fade 0.1)
  (Cue 3 "Break" :set {szene (Break)} :fade 0.05))
(if (= (control szene) (Drop)) 1 0)
;; @ 0 (Go Abend)
;; @ 2 (Go Abend)
```
