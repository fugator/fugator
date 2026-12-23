---
type: rule
id: RASTER-84
title: "Der Typ eines Aggregats über ein Raster"
status: decided
decisions:
  - "[[ADR-0111]]"
implementation: "`type_operation` in [[64-collections]] nimmt das Element einer Liste und den Texel eines Rasters an derselben Stelle."
---
# RASTER-84 Der Typ eines Aggregats über ein Raster

> Ein Aggregat über ein Raster hat den Typ, den es über eine Liste aus dessen Texeln hätte, als Wert auf der GPU.

Satz N18 zu Punkt P2 ([[ADR-0111]], ohne Karte); dass Aggregate einen Wert auf der GPU geben, sagt [[RASTER-33]], und welche Werte sie nehmen, [[COLL-50]].

```fuga clean value=gpu[2] size=2x1
(count (generate (rel 1.0) (fn [p] p.uv.x)))
```

```fuga clean value=gpu[1] size=2x1
(sum (generate (rel 1.0) (fn [p] p.px.x)))
```

```fuga clean value=gpu[0.75] size=2x1
(max-of (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)
```

```fuga clean value=gpu[true] size=2x1
(any (generate (rel 1.0) (fn [p] (< p.uv.x 0.5))))
```

Auch Vektoren und Farben addieren `sum` und `mean` ([[COLL-71]]):

```fuga clean value=gpu[0.5] size=2x1
(let [m (mean (generate (rel 1.0) (fn [p] p.uv)) :else (vec2 0.0 0.0))]
  m.x)
```

Über Texel, die sich nicht addieren lassen, ist `sum` falsch, wie über eine solche Liste:

```fuga finding=E-TYP-09@1 size=2x1
(sum (generate (rel 1.0) (fn [p] (< p.uv.x 0.5))))
```

```fuga finding=E-TYP-09@1 size=2x1
(+ (count (generate (rel 1.0) (fn [p] p.uv.x))) 0.5)
```

`:else` hat den Typ der Texel, und eine Zahl ohne Punkt wird dabei zu ihm:

```fuga clean value=gpu[0.5] size=2x1
(mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0)
```

```fuga finding=E-TYP-09@1 size=2x1
(mean (generate (rel 1.0) (fn [p] p.uv.x)) :else false)
```

Ohne `:else` bleibt `mean` über einem Raster `E-SAMMLUNG-01` ([[RASTER-56]]), auch wo ein Name der Bibliothek das Raster gibt (Folgerung Z6); SZ-04 schreibt in Zeile 15 `(readback (mean (luma bild)) 0.0)`:

```fuga finding=E-SAMMLUNG-01@2 size=2x1
(let [bild (generate (rel 1.0) (fn [p] (rgb 0.5 0.5 0.5)))]
  (readback (mean (luma bild)) 0.0))
```

```fuga clean value=0.0,0.5 size=2x1 ticks=2
(let [bild (generate (rel 1.0) (fn [p] (rgb 0.5 0.5 0.5)))]
  (readback (mean (luma bild) :else 0.0) 0.0))
```

Ob ein Parameter eine Sammlung oder ein Raster ist, sagt der Prüfer an einem Gebrauch; `count` nimmt nur eine Sammlung und gibt einen `Int`:

```fuga finding=E-TYP-09@2
(let [f (fn [xs]
          (if true (count xs) (fill (pixels 2 1) 1)))]
  1)
```
