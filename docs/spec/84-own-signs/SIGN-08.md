---
type: rule
id: SIGN-08
title: "Über Rastern aus eigenen Typen"
status: decided
decisions:
  - "[[ADR-0130]]"
implementation: "Ein Raster aus Records kennt das Modell nicht (Kasten `raster-signatures` in [[67-rasters]])."
---
# SIGN-08 Über Rastern aus eigenen Typen

> Über Rastern aus eigenen Typen rechnet ein eigenes Rechenzeichen Texel für Texel, nicht Feld für Feld.

Satz N11 zu W4 ([[ADR-0130]]). Der Operator über Texeln bedeutet `generate` über ihre gemeinsame Größe, mit dem Operator auf den Texeln an derselben Stelle ([[RASTER-30]]); für ein eigenes Rechenzeichen gilt das und nicht, was [[RASTER-08]] über jede Rechnung sagt. Mit dem Wert i an jedem Texel, mal sich selbst, verlangt der Satz −1 an jedem Texel; Feld für Feld wäre es i. Das Modell kennt kein Raster aus Records und hält an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(defrecord Complex (re Float) (im Float))
(defop * [(a Complex) (b Complex)] -> Complex
  (Complex :re (- (* a.re b.re) (* a.im b.im))
           :im (+ (* a.re b.im) (* a.im b.re))))
(let [r (generate (rel 1.0) (fn [p] (Complex :re 0.0 :im 1.0)))
      q (* r r)]
  q.re)
```

Am einzelnen Texel, in einem `generate`, rechnet das Modell es. An den Orten 0.25 und 0.75 ist der Realteil von (x + i)² gleich x² − 1:

```fuga clean value=2x1[-0.9375;-0.4375] size=2x1
(defrecord Complex (re Float) (im Float))
(defop * [(a Complex) (b Complex)] -> Complex
  (Complex :re (- (* a.re b.re) (* a.im b.im))
           :im (+ (* a.re b.im) (* a.im b.re))))
(generate (rel 1.0) (fn [p]
  (let [z (Complex :re p.uv.x :im 1.0)
        w (* z z)]
    w.re)))
```
