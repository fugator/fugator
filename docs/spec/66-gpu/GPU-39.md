---
type: rule
id: GPU-39
title: "Geometrie im Delegate lesen"
status: decided
source: "kern 9.2"
decisions:
  - "[[ADR-0058]]"
implementation: "Geometrie und Kurven kennt das Modell nicht (Kasten library in [[20-expressions]])."
---
# GPU-39 Geometrie im Delegate lesen

> Geometrie im Delegate lesen

Zeile 14 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-03`; der Ausweg sind die Slots von `draw` (wie F17). `(generate (rel 1.0) (fn [p] (length-of linie)))` mit `linie` einer Kurve; das Modell hält an `length-of`:

```fuga clean open=library size=2x1
(let [linie 1.0]
  (generate (rel 1.0) (fn [p] (length-of linie))))
```
