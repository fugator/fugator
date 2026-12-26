---
type: rule
id: LIB-62
title: "Aus NaN wird die untere Grenze"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "Jede Stelle begrenzt so, dass die untere Grenze zuerst steht: Python gibt bei `max(0.0, NaN)` 0.0, und `f_clamp` in [[78-math]] ruft `max` und `min` der Bibliothek."
---
# LIB-62 Aus NaN wird die untere Grenze

> Wo eine Regel eine `Float` auf einen Bereich begrenzt, etwa `:grow` auf 0 bis 1, wird aus NaN die untere Grenze, wie bei `clamp`.

Satz N27 zu P3 ([[ADR-0162]]). `clamp` ist `max` und dann `min` ([[LIB-16]]), und beide lassen NaN weg ([[LIB-14]], [[LIB-15]]). Ebenso begrenzen etwa [[MATH-28]], [[MATH-48]] und [[DRAW-29]]:

```fuga clean value=[0.0|0.0]
[(clamp (/ 0.0 0.0) 0.0 1.0) (smoothstep 0.0 1.0 (/ 0.0 0.0))]
```

```fuga clean value=[0.5|0.0|0.0|1.0]
(let [c (gradient-map (/ 0.0 0.0) (rgb 0.5 0 0) (rgb 1 1 1))] [c.r c.g c.b c.a])
```
