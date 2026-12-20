---
type: rule
id: GPU-39
title: "Geometrie im Delegate lesen"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "Kein Operator des Modells rechnet aus einer Kurve ([[DRAW-04]]); was es täte, gehört der Bibliothek (Kasten library in [[20-expressions]]). Eine Kurve im GPU-Körper meldet schon [[GPU-24]] oder [[GPU-28]]."
---
# GPU-39 Geometrie im Delegate lesen

> Geometrie im Delegate zu lesen ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Geometrie im Delegate lesen“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 14 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-03`; der Ausweg sind die Slots von `draw` (wie F17). `(generate (rel 1.0) (fn [p] (length-of linie)))` mit `linie` einer Kurve; das Modell hält an `length-of`:

```fuga clean open=library size=2x1
(let [linie 1.0]
  (generate (rel 1.0) (fn [p] (length-of linie))))
```
