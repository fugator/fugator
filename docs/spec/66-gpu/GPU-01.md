---
type: rule
id: GPU-01
title: "Den Ort bestimmen Typ und Stelle"
status: decided
source: "W7 Regel 1"
decisions:
  - "[[ADR-0058]]"
implementation: "shown und gpu_bodies in [[66-gpu]]."
---
# GPU-01 Den Ort bestimmen Typ und Stelle

> Den Ort eines Werts bestimmt sein Typ, den Ort einer Rechnung die Stelle, an der sie steht.

Der Satz aus W7 Regel 1, wörtlich ([[ADR-0058]], Z1.1). `n` ist ein Wert der CPU, 5. Dieselbe Schleife ergibt auf oberster Ebene 5.0; im Delegate von `generate` steht sie in einem GPU-Körper, und dort ist sie ohne Zahl im Text `E-SCHLEIFE-02` ([[GPU-43]]):

```fuga clean value=5.0
(let [n 5]
  (fold 0.0 (range n) (fn [s i] (+ s 1.0))))
```

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(let [n 5]
  (generate (rel 1.0) (fn [p] (fold 0.0 (range n) (fn [s i] (+ s 1.0))))))
```
