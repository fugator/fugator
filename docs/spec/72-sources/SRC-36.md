---
type: rule
id: SRC-36
title: "Die Breite eines Strichs"
status: proposed
decisions:
  - "[[ADR-0190]]"
implementation: "keiner: Was `Pen` liefert, schreibt im Modell das Drehbuch eines Beispiels ([[ADR-0091]])"
---
# SRC-36 Die Breite eines Strichs

> Ein Gerät der Art `Pen` gibt jedem `PenStroke` die `width` 0.008, mit dem Stift und mit der Maus.

Johannes' Antwort vom 29.12.2026 ([[ADR-0190]]). Die Welt ist 2 hoch, von -1 bis 1 ([[SRC-26]]); 0.008 sind also auf einem Bild mit 1080 Zeilen etwa 4 Pixel. `draw-strokes` liest das Feld von selbst ([[DRAW-56]]).

Wer mehr will, rechnet es im Programm, etwa mit einem Regler. Der Strich kommt in Tick 1 an und wird viermal so breit:

```fuga clean value=0.0,0.03200000151991844,0.0
(use core input)
(Pen stift)
(Control dicke :default 4.0 :range [1 20])
(fold 0.0 (port stift pen)
  (fn [b e] (match e ((Committed s) (* s.width (control dicke))))))
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```
