---
type: rule
id: RASTER-40
title: "Im Körper über eine GPU-Sammlung der Wert des Elements"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "Der Körper eines for-each über einen Pool auf der GPU rechnet je Element ([[GPU-05]]); lifted_condition in [[GPU-30]] meldet dort nichts."
---
# RASTER-40 Im Körper über eine GPU-Sammlung der Wert des Elements

> Im Körper eines `for-each` über eine GPU-Sammlung ist die Bedingung einer Form der Wert des Elements.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Im Körper eines `for-each` über eine GPU-Sammlung: Wert des Elements.“, mit der Quelle E8. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E8, wörtlich ([[ADR-0058]], Z1.55). Ein Pool auf der GPU mit 0.25 und 0.75:

```fuga clean value=gpu<0.0|1.0>
(let [ps (pool Float :capacity 2 :init (fn [i] (if (< i 1) 0.25 0.75)))]
  (for-each [x ps] (if (< 0.5 x) 1.0 0.0)))
```
