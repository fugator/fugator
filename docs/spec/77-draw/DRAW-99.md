---
type: rule
id: DRAW-99
title: "Ein Wert von :fragment, den kein Raster trägt"
status: proposed
diagnostic: E-ZEICHNEN-08
decisions:
  - "[[ADR-0129]]"
---
# DRAW-99 Ein Wert von `:fragment`, den kein Raster trägt

> Gibt `:fragment` ohne `:depth true` einen Wert, der kein Record, keine `Color`, keine Zahl, kein Vektor, kein `Bool` und kein Enum ohne Payload ist, ist es `E-ZEICHNEN-08`.

Satz N12 ([[ADR-0129]], ohne Karte), Antwort auf [[NR-105]]. Als Feld eines Records ist ein solcher Wert schon `E-ZEICHNEN-08` ([[DRAW-86]]), mit `:depth true` auch ([[DRAW-88]]). Eine `Duration`:

```fuga finding=E-ZEICHNEN-08@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (seconds 1.0)))
```

Ein Fall eines Enums mit Payload, auch einer, der selbst keine trägt; ein Enum ohne Payload geht ([[DRAW-84]]):

```fuga finding=E-ZEICHNEN-08@2 size=2x2
(defenum Marke (Leer) (Wert (w Float)))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Leer)))
```

```fuga clean value=2x2[(Voll);(Leer)|(Leer);(Leer)] size=2x2
(defenum Marke (Leer) (Voll))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Voll)))
```

Für `draw-strokes` gilt dasselbe ([[DRAW-89]]):

```fuga finding=E-ZEICHNEN-08@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes [(Spur :curve (curve [(vec2 -1.0 0.0) (vec2 1.0 0.0)]) :width 0.5 :color (rgb 1.0 1.0 1.0))] :fragment (fn [f s] (seconds 1.0)))
```

Eine Liste ist dazu im GPU-Körper `E-GPU-04` ([[GPU-29]]):

```fuga finding=E-GPU-04@1,E-ZEICHNEN-08@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (list 1)))
```

## Modell

```python
@rule('DRAW-99')
def value_without_raster(facts):
    t = typing(facts)
    for node, value in drawn_values(facts):
        whole = seen(value, t)
        if known_type(whole) and fields_in(whole, t) is None and not raster_type(whole, t) and not depth_true(node):    # with it DRAW-88
            yield Finding('E-ZEICHNEN-08', node.line, f'ein Raster trägt keinen Wert vom Typ {show_type(whole)}')
```
