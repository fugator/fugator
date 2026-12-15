---
type: rule
id: GPU-16
title: "Eine Rechnung auf der GPU bedeutet dieselbe auf der CPU"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "Das Modell rechnet jede Rechnung auf der CPU, Texel für Texel und Element für Element; was die GPU davon abweichen darf, sagt [[AN-03]]."
---
# GPU-16 Eine Rechnung auf der GPU bedeutet dieselbe auf der CPU

> Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel und Element für Element.

Satz N1 zu F1, Karte 1 „A: Wert der CPU-Referenz“ ([[ADR-0058]]). Er gilt für `generate`, Lifting und Pools; `draw` kommt später. Bei 2 × 1:

```fuga clean value=2x1[0.30000001192092896;0.3499999940395355] size=2x1
(generate (rel 1.0) (fn [p] (* 0.1 (+ p.uv.x 2.75))))
```
