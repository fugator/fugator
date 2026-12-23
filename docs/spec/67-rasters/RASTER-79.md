---
type: rule
id: RASTER-79
title: "Zwei pixels mit verschiedenen Zahlen"
status: proposed
diagnostic: E-GROESSE-01
decisions:
  - "[[ADR-0129]]"
implementation: "`sizes_differ` und `different` in [[RASTER-22]]"
---
# RASTER-79 Zwei `pixels` mit verschiedenen Zahlen

> Auch zwei `(pixels …)` mit verschiedenen Zahlen im Text stehen beim Übersetzen als verschieden fest; dann ist es `E-GROESSE-01`.

Satz N14 ([[ADR-0129]]), Karte zu [[NR-107]]. [[RASTER-22]] sagt dasselbe von zwei `(rel …)` und zwei `(vox …)`:

```fuga finding=E-GROESSE-01@1
(+ (generate (pixels 2 1) (fn [p] 1.0)) (generate (pixels 4 1) (fn [p] 2.0)))
```

```fuga clean value=2x1[3.0;3.0]
(+ (generate (pixels 2 1) (fn [p] 1.0)) (generate (pixels 2 1) (fn [p] 2.0)))
```

Es genügt, dass sie sich in der Höhe unterscheiden, auch durch einen Namen und `size-of` hindurch:

```fuga finding=E-GROESSE-01@3
(let [a (generate (pixels 2 1) (fn [p] 1.0))
      b (generate (pixels 2 2) (fn [p] 1.0))]
  (select (< 0.5 a) a (generate (size-of b) (fn [p] 2.0))))
```

Steht kein Literal da, prüft erst die Laufzeit ([[RASTER-24]]):

```fuga clean value=2x1[3.0;3.0]
(let [n 2]
  (+ (generate (pixels n 1) (fn [p] 1.0)) (generate (pixels 2 1) (fn [p] 2.0))))
```

Auch neben einer Größe aus `(rel k)` prüft sie: Wie groß die ist, sagt erst die Bezugsgröße ([[RASTER-17]]).

```fuga clean open=failure size=4x1
(+ (generate (pixels 2 1) (fn [p] 1.0)) (generate (rel 1.0) (fn [p] 2.0)))
```
