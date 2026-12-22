---
type: rule
id: MATH-03
title: "Kein Operator scheitert"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Kein Code dieses Kapitels lässt einen Ausdruck scheitern. Wo ein Ergebnis NaN oder Unendlich ist ([[MATH-15]], [[MATH-18]], [[MATH-19]]), ist es ein Wert, den das Modell nicht rechnet; dort hält es am Kasten `non-finite` in [[20-expressions]] an."
---
# MATH-03 Kein Operator scheitert

> Kein Operator dieses Teils scheitert.

Satz N3 zu P1 ([[ADR-0107]]). Native Operatoren können scheitern, „wenn sie es nicht ausschließen“ (NE3 Nr. 1); dieser Satz schließt es aus, auch an NaN: „Im Tick sind NaN und Unendlich gewöhnliche Werte nach IEEE 754. Nichts scheitert an ihnen.“ ([[ADR-0017]]). Wo eine Formel durch 0 teilen würde, sagt ein Satz, was herauskommt, etwa bei gleichen Kanten ([[MATH-28]]) und beim Nullvektor ([[MATH-24]]):

```fuga clean value=0.0
(smoothstep 0.5 0.5 0.4)
```

```fuga clean value=[0.0|0.0]
(let [v (limit-length (vec2 0.0 0.0) 0.0)] [v.x v.y])
```

Außerhalb seines Bereichs gibt `gradient-map` die letzte Farbe ([[MATH-48]]):

```fuga clean value=[1.0|1.0|1.0|1.0]
(let [c (gradient-map 2.0 (rgb 0 0 0) (rgb 1 1 1))] [c.r c.g c.b c.a])
```

Ein NaN ist ein Wert, kein Scheitern ([[MATH-15]]); das Modell rechnet es nicht:

```fuga clean open=non-finite
(asin 2.0)
```
