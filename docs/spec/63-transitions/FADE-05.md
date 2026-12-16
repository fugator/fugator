---
type: rule
id: FADE-05
title: "Gewichte über ein Enum"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]] macht die Gewichte, je Fall ein Paar aus Wert und Gewicht; `eval_xfade` in [[63-transitions]] liest sie"
---
# FADE-05 Gewichte über ein Enum

> Das erste Argument von `xfade` sind Gewichte über ein Enum: je Fall höchstens ein Eintrag, mit einem Wert dieses Falls und einem Gewicht über 0.

Die Antwort A auf Karte 1 ([[ADR-0070]], F1). Der Wert eines Eintrags trägt seinen Payload. Gewichte schreibt ein Programm nicht hin; es bekommt sie vom Operator hinter `:time` ([[FADE-29]]). Mit `:time 0.06666667` ist jeder Schritt in `main` 0.25 ([[FADE-29]]); im fünften Tick haben `(A)`, `(B)` und `(C)` je einen Eintrag:

```fuga clean value=1.0,1.0,1.25,1.5,2.3333332538604736,4.0,4.0
(defenum Drei (A) (B) (C))
(let [t (+ (prev t 0) 1)
      d (if (< t 3) (A) (if (< t 5) (B) (C)))]
  (xfade d :time 0.06666667 ((A) 1.0) ((B) 2.0) ((C) 4.0)))
```
