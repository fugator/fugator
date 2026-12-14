---
type: rule
id: GPU-28
title: "Feld wechselnder Größe im GPU-Delegate"
status: decided
source: "kern 9.2"
decisions:
  - "[[ADR-0058]]"
implementation: "Felder wechselnder Größe, Records und Kurven kennt das Modell nicht (Kasten records in [[56-records]])."
---
# GPU-28 Feld wechselnder Größe im GPU-Delegate

> Feld wechselnder Größe im GPU-Delegate lesen

Zeile 3 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-03`; der Ausweg sind Felder fester Größe (F17). Im Dokument ist es `:color` an `draw-strokes`, das eine Kurve liest; das Modell hält an `draw-strokes`:

```fuga clean open=library
(draw-strokes striche :color (fn [s] (if (< 100.0 (length-of s.curve)) (rgb 1 0 0) s.color)))
```
