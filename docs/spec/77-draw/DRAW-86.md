---
type: rule
id: DRAW-86
title: "Ein Feld, das kein Raster trägt"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-ZEICHNEN-08
---
# DRAW-86 Ein Feld, das kein Raster trägt

> Hat der Record, den `:fragment` gibt, ein Feld, dessen Typ keine `Color`, keine Zahl, kein Vektor, kein `Bool` und kein Enum ohne Payload ist, ist es `E-ZEICHNEN-08`.

Satz S3 aus F1 Teil 2 ([[ADR-0104]], ohne Karte; beantwortet [[NR-01]]). Ein Raster trägt, was [[RASTER-50]] ein Format gibt. Ein Record in einem Record:

```fuga finding=E-ZEICHNEN-08@3 size=2x2
(defrecord Innen (a Float))
(defrecord Aussen (i Innen))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Aussen :i (Innen :a 1.0))))
```

Ein Fall eines Enums mit Payload, und eine `Duration`:

```fuga finding=E-ZEICHNEN-08@3 size=2x2
(defenum Marke (Leer) (Wert (w Float)))
(defrecord Lage (farbe Color) (marke Marke))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :marke (Leer))))
```

```fuga finding=E-ZEICHNEN-08@2 size=2x2
(defrecord Lage (farbe Color) (dauer Duration))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :dauer (seconds 1.0))))
```

Eine Liste ist dazu im GPU-Körper `E-GPU-04` ([[GPU-29]]):

```fuga finding=E-GPU-04@2,E-ZEICHNEN-08@2 size=2x2
(defrecord Xs (xs (List Int)))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Xs :xs (list 1))))
```

Felder aus `Color`, einer Zahl, einem Vektor, `Bool` und einem Enum ohne Payload sind gültig:

```fuga clean value=2x2[(Voll);(Leer)|(Leer);(Leer)] size=2x2
(defenum Art (Leer) (Voll))
(defrecord Lage (farbe Color) (h Float) (v Vec3) (an Bool) (art Art))
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace
          :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :h 0.5 :v (vec3 1.0 1.0 1.0) :an true :art (Voll))))]
  b.art)
```

## Modell

```python
@rule('DRAW-86')
def field_without_raster(facts):
    t = typing(facts)
    for node, value in drawn_values(facts):
        whole = seen(value, t)
        bad = [name for name, typ in fields_drawn(value, t).items() if known_type(typ) and not raster_type(typ, t)]
        if fields_in(whole, t) is not None and bad:
            yield Finding('E-ZEICHNEN-08', node.line, f'das Feld {bad[0]} von {whole.name} trägt kein Raster: es ist keine Color, keine Zahl, kein Vektor, kein Bool und kein Enum ohne Payload')
```
