---
type: rule
id: GPU-35
title: "Nativer Operator pro Element"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "Native Operatoren kennt das Modell nicht (Kasten library in [[20-expressions]])."
---
# GPU-35 Nativer Operator pro Element

> Ein nativer Operator pro Element einer GPU-Sammlung ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „nativer Operator pro Element“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 10 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-07`; der Ausweg ist ein Operator über die ganze Sammlung (F39). `(Teilchen :pos (schubse t.pos))` im Körper eines `for-each` über einen GPU-Pool; das Modell hält an `schubse`:

```fuga clean open=library
(let [ps (pool Float :capacity 2)]
  (for-each [t ps] (schubse t)))
```
