---
type: rule
id: RASTER-55
title: "Aggregate nehmen die Texel Zeile für Zeile"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "positions in [[RASTER-04]] ordnet die Texel; tree in [[COLL-52]] rechnet über die Folge."
---
# RASTER-55 Aggregate nehmen die Texel Zeile für Zeile

> Ein Aggregat über ein Raster nimmt die Texel Zeile für Zeile, in einer Zeile nach steigendem `x`, die Zeilen nach steigendem `y`, in einem Volumen die Schichten nach steigendem `z`, und rechnet über diese Folge wie über eine Liste.

Satz N5 zu F3, Karte 3 „A: Zeile für Zeile, Baum wie bei Listen“ ([[ADR-0058]]). `(sum r)` mit `r` = `[100000000.0 1.0 -100000000.0 | 1.0 1.0 1.0]` ergibt 2.0: Der Baum rechnet (1e8 + 1.0) = 1e8, (−1e8 + 1.0) = −1e8 und (1.0 + 1.0) = 2.0, dann 1e8 − 1e8 = 0.0 und 0.0 + 2.0. Spalte für Spalte gingen die Texel 1e8, 1.0, 1.0, 1.0, −1e8, 1.0 in den Baum, und es käme 0.0 heraus:

```fuga clean value=gpu[2.0] size=3x2
(let [r (generate (rel 1.0)
                  (fn [p] (if (< 0 p.px.y) 1.0 (if (< p.px.x 1) 100000000.0 (if (< p.px.x 2) 1.0 -100000000.0)))))]
  (sum r))
```

In einem Volumen kommen die Schichten nacheinander: Mit 3 × 1 × 2 und denselben Zahlen, die Schicht mit `p.px.z` 0 vorn, gehen 1e8, 1.0, −1e8, 1.0, 1.0, 1.0 in den Baum, und es ist wieder 2.0. Nähme das Aggregat in jeder Lage erst die Schichten, wäre es die Folge 1e8, 1.0, 1.0, 1.0, −1e8, 1.0 und 0.0:

```fuga clean value=gpu[2.0]
(sum (generate (vox 3 1 2)
               (fn [p] (if (< 0 p.px.z) 1.0 (if (< p.px.x 1) 100000000.0 (if (< p.px.x 2) 1.0 -100000000.0))))))
```
