---
type: rule
id: NATIVE-10
title: "Solange `x` nie endlich war"
status: decided
implementation: "`step_delay` in [[NATIVE-06]] lässt Einträge weg, die nichts halten (`nothing_held`)"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-10 Solange `x` nie endlich war

> Frühere Aktivierungen, bis zu denen `x` nie endlich war, zählen für `delay` nicht.

Satz N10 zu P4 ([[ADR-0131]]). `delay` hebt auf wie eine Zelle ([[NATIVE-09]]), und die nimmt so etwas nicht an: „Statt NaN oder Unendlich behält sie ihren alten Wert (je Zahl, Vektor, Farbe oder Texel; endlich im Format der Zelle)“ (`kern.md` 4.1 Nr. 8). Ein kaputter Texel verdirbt also nicht das ganze Bild. Einen alten Wert gibt es aber erst, wenn `x` einmal endlich war; vorher ist nichts da, was man geben könnte.

Ist `x` in acht Ticks 1, 2, NaN, NaN, 5, 6, 7, 8, gibt `(delay x 0.05)` 1, 1, 1, 1, 2, 2, 2, 5. Ist es NaN, NaN, 5, 6, gibt es NaN, NaN, 5, 5: In den ersten zwei Ticks zählt nur die jetzige Aktivierung, und deren Wert kommt heraus, wie er ist. Ebenso gibt `(delay x 0)` ein NaN in seinem Tick weiter, wie `history` es tut.

```fuga clean value=1.0,1.0,1.0,1.0,2.0,2.0,2.0,5.0
(let [t (+ (prev t 0) 1)]
  (delay (if (or (= t 3) (= t 4)) (/ 0.0 0.0) (float t)) 0.05))
```

```fuga clean value=NaN,NaN,5.0,5.0
(let [t (+ (prev t 0) 1)]
  (delay (if (< t 3) (/ 0.0 0.0) (+ 2.0 (float t))) 0.05))
```

```fuga clean value=1.0,2.0,NaN,4.0
(let [t (+ (prev t 0) 1)]
  (delay (if (= t 3) (/ 0.0 0.0) (float t)) 0))
```

`x` ist -0.5, -1.0, `inf`, 1.0; im vierten Tick ist die erste Aktivierung drei Ticks her:

```fuga clean value=-0.5,-0.5,-0.5,-0.5
(let [t (+ (prev t 0) 1)
      x (/ 1.0 (- (float t) 3.0))]
  (delay x 0.05))
```
