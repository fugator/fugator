---
type: rule
id: GPU-35
title: "Nativer Operator pro Element"
status: decided
source: "kern 9.2"
decisions:
  - "[[ADR-0058]]"
implementation: "Native Operatoren kennt das Modell nicht (Kasten library in [[20-expressions]])."
---
# GPU-35 Nativer Operator pro Element

> nativer Operator pro Element

Zeile 10 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-07`; der Ausweg ist ein Operator über die ganze Sammlung (F39). `(Teilchen :pos (schubse t.pos))` im Körper eines `for-each` über einen GPU-Pool; das Modell hält an `schubse`:

```fuga clean open=library
(let [ps (pool Float :capacity 2)]
  (for-each [t ps] (schubse t)))
```
