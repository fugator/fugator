---
type: rule
id: LAYER-01
title: "Ein Record hinter :fragment gibt ein Raster aus Records"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`target_type` in [[DRAW-22]] gibt den Typ, `finished` in [[DRAW-42]] das Raster."
---
# LAYER-01 Ein Record hinter `:fragment` gibt ein Raster aus Records

> Ohne `:depth true` ist der Record aus Rastern, den `draw` und `draw-strokes` geben, auch das Raster aus dem Record, den `:fragment` gibt.

Satz N3 ([[ADR-0150]]), Karte zu [[NR-152]]. [[RASTER-08]] setzt beides gleich, und [[DRAW-38]] gibt das Ziel. Ein Operator, der `(Texture Lage)` nimmt, fragt also nicht, ob `generate` oder `draw` das Bild gemacht hat:

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(defrecord Lage (a Float) (b Float))
(defop hell [(l (Texture Lage))] -> (Texture Float) l.a)
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Lage :a 1.0 :b 0.5)))]
  (hell g))
```

Einen Operator, der den Record nimmt, liftet es ([[RASTER-30]]), und `texel` gibt einen davon:

```fuga clean value=2x2[1.5;0.5625|0.5625;0.0] size=2x2
(defrecord Lage (a Float) (b Float))
(defop zusammen [(l Lage)] -> Float (+ l.a l.b))
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Lage :a 1.0 :b 0.5)))]
  (zusammen g))
```

```fuga clean value=gpu[0.5] size=2x2
(defrecord Lage (a Float) (b Float))
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Lage :a 1.0 :b 0.5)))
      l (texel g (ivec2 0 0))]
  l.b)
```

Ebenso, was `draw-strokes` gibt, und in ein Bild aus `generate` passt es als Zelle:

```fuga clean value=2x2[0.5;0.5|0.5;0.5],2x2[0.5;0.1875|0.1875;0.0] size=2x2 ticks=2
(defrecord Lage (a Float) (b Float))
(let [t (+ (prev t 0) 1)
      m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      leer (generate (rel 1.0) (fn [p] (Lage :a 0.0 :b 0.5)))
      g (if (< t 2) leer (draw m :fragment (fn [f i] (Lage :a 1.0 :b 0.5))))]
  g.b)
```

Mit einem anderen Record passt es nicht:

```fuga finding=E-TYP-09@5 size=2x2
(defrecord Lage (a Float) (b Float))
(defrecord Andere (a Float) (b Float))
(defop hell [(l (Texture Andere))] -> (Texture Float) l.a)
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Lage :a 1.0 :b 0.5)))]
  (hell g))
```
