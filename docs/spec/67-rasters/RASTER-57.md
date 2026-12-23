---
type: rule
id: RASTER-57
title: "Zustand pro Pixel ist prev auf dem ganzen Raster"
status: decided
source: "E9 Regel 11"
decisions:
  - "[[ADR-0058]]"
implementation: "`eval_prev` in [[PREV-02]] hält den ganzen Wert in der Zelle; wann umgerechnet wird, sagen [[RASTER-76]] und [[RASTER-77]], wie, [[RASTER-58]]."
---
# RASTER-57 Zustand pro Pixel ist prev auf dem ganzen Raster

> Zustand pro Pixel ist `prev` auf dem ganzen Raster; bei Größenänderung wird umgerechnet.

Der Satz aus E9 Regel 11, wörtlich ([[ADR-0058]], Z1.32). Im ersten Tick `[1.0 2.0 | 3.0 4.0]`, im zweiten `[2.0 4.0 | 6.0 8.0]`:

```fuga clean value=2x2[1.0;2.0|3.0;4.0],2x2[2.0;4.0|6.0;8.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) a)]
  s)
```

Die Umrechnung bei einer anderen Größe sagt [[RASTER-58]], und wann sich die Größe in einer Zelle ändert, [[RASTER-76]]. Hat der Startwert eine andere Größe, scheitert der Ausdruck wie jeder mit zwei Größen ([[RASTER-24]]):

```fuga finding=W-HINWEIS-30@3 value=_ size=2x2
(let [a (generate (rel 1.0) (fn [p] 1.0))
      k 0.5
      s (+ (prev s (generate (rel k) (fn [p] 0.0))) a)]
  s)
```
