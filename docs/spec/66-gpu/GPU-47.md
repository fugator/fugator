---
type: rule
id: GPU-47
title: "Abbruch nach GPU-Daten ist ein Fehler"
status: decided
source: "E10, Schleifen"
decisions:
  - "[[ADR-0058]]"
implementation: "count_on_the_gpu in [[GPU-27]]."
---
# GPU-47 Abbruch nach GPU-Daten ist ein Fehler

> Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler (Muster: Schrittzahl im `prev`, nachregeln über Readback).

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.47). Das Muster: die Schrittzahl im `prev`, nachgeregelt über `readback`:

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (iterate-until a (fn [t i] (* t 0.5)) (fn [t] (< (mean t :else 0.0) 0.1)) :max 8))
```
