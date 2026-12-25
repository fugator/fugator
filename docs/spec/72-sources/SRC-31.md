---
type: rule
id: SRC-31
title: "Der Druck der Maus"
status: proposed
decisions:
  - "[[ADR-0168]]"
implementation: "keiner: Was `Pen` liefert, schreibt im Modell das Drehbuch eines Beispiels ([[ADR-0091]]), ohne zu sagen, ob es vom Stift oder von der Maus kommt; die Werte eines `PenSample` baut es erst mit den Typen von [[SRC-04]]"
---
# SRC-31 Der Druck der Maus

> In einem Strich der Maus hat jedes `PenSample` den `pressure` 0.5 und den `tilt` null.

Antwort 1 auf [[NR-221]] ([[ADR-0168]]). [[SRC-30]] sagt, dass der Druck immer gleich ist; hier steht, welcher es ist. Ein Strich mit der Maus ist damit so breit wie einer mit mittlerem Druck, und wer danach den Stift nimmt, findet Breiten vor, die nach oben und nach unten Platz haben. Browser geben einer Maus mit gedrückter Taste denselben Wert.

Diese Breite wächst mit dem Druck. Von Hand gibt sie mit der Maus 0.015, also die Hälfte von 0.03; das Modell hält an `PenSample` an, bis es die Typen von [[SRC-04]] kennt:

```fuga clean open=library
(use core input)
(let [s (PenSample :pos (vec2 0.5 0.5) :pressure 0.5 :tilt (vec2 0.0 0.0))]
  (* 0.03 s.pressure))
```
