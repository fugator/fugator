---
type: rule
id: NATIVE-10
title: "Solange `x` nie endlich war"
status: decided
implementation: "keiner: Eine Zahl, die nicht endlich ist, kennt das Modell nicht (Kasten `non-finite` in [[20-expressions]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-10 Solange `x` nie endlich war

> Frühere Aktivierungen, bis zu denen `x` nie endlich war, zählen für `delay` nicht.

Satz N10 zu P4 ([[ADR-0131]]). `delay` hebt auf wie eine Zelle ([[NATIVE-09]]), und die nimmt so etwas nicht an: „Statt NaN oder Unendlich behält sie ihren alten Wert (je Zahl, Vektor, Farbe oder Texel; endlich im Format der Zelle)“ (`kern.md` 4.1 Nr. 8). Ein kaputter Texel verdirbt also nicht das ganze Bild. Einen alten Wert gibt es aber erst, wenn `x` einmal endlich war; vorher ist nichts da, was man geben könnte.

Ist `x` in acht Ticks 1, 2, NaN, NaN, 5, 6, 7, 8, gibt `(delay x 0.05)` 1, 1, 1, 1, 2, 2, 2, 5. Ist es NaN, NaN, 5, 6, gibt es NaN, NaN, 5, 5: In den ersten zwei Ticks zählt nur die jetzige Aktivierung, und deren Wert kommt heraus, wie er ist. Ebenso gibt `(delay x 0)` ein NaN in seinem Tick weiter, wie `history` es tut.

Das Modell rechnet nur mit endlichen Zahlen und hält vorher an (Kasten `non-finite` in [[20-expressions]]):

```fuga clean open=non-finite ticks=4
(let [t (+ (prev t 0) 1)
      x (/ 1.0 (- (float t) 3.0))]
  (delay x 0.05))
```
