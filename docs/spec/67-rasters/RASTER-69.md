---
type: rule
id: RASTER-69
title: ":zero bei einem Enum"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# RASTER-69 `:zero` bei einem Enum

> Außerhalb des Rasters liest `:zero` bei einem Enum seinen ersten Fall, wie er in `defenum` steht.

Satz S21 aus F8 ([[ADR-0104]], ohne Karte; beantwortet [[NR-80]]), wie ein neues Ziel von `draw` mit dem ersten Fall beginnt ([[DRAW-24]]). Ein Raster aus Fällen gibt `draw` ([[DRAW-84]]); das Dreieck trifft den Texel links oben:

```fuga clean value=gpu[(Rot)] size=2x2
(defenum Ampel (Rot) (Gelb) (Gruen))
(let [r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Gelb)))]
  (texel r (ivec2 -1 0) :edge :zero))
```

Mit `:clamp` liest es den Texel am Rand, innerhalb des Rasters den Texel selbst:

```fuga clean value=gpu[(Gelb)] size=2x2
(defenum Ampel (Rot) (Gelb) (Gruen))
(let [r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Gelb)))]
  (texel r (ivec2 -1 0) :edge :clamp))
```

```fuga clean value=gpu[(Rot)] size=2x2
(defenum Ampel (Rot) (Gelb) (Gruen))
(let [r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Gelb)))]
  (texel r (ivec2 1 1) :edge :zero))
```

Es ist der erste Fall, wie `defenum` ihn schreibt, nicht der, den das Programm zeichnet:

```fuga clean value=gpu[(Gruen)] size=2x2
(defenum Ampel (Gruen) (Rot) (Gelb))
(let [r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Gelb)))]
  (texel r (ivec2 0 -1) :edge :zero))
```

Ebenso `sample` mit `:filter :nearest` ([[RASTER-61]]):

```fuga clean value=gpu[(Rot)] size=2x2
(defenum Ampel (Rot) (Gelb) (Gruen))
(let [r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Gelb)))]
  (sample r (vec2 -0.5 0.25) :edge :zero :filter :nearest))
```

Ein Raster aus Fällen, das `generate` rechnet, kennt das Modell nicht; es hält schon an `generate` (Kasten `raster-signatures` in [[67-rasters]]), anders als im Dokument des Pakets, das dort `gpu[(Rot)]` nennt:

```fuga clean open=raster-signatures
(defenum Ampel (Rot) (Gelb) (Gruen))
(texel (generate (vox 2 1 1) (fn [p] (Gelb))) (ivec3 -1 0 0) :edge :zero)
```

## Modell

Welcher Fall der erste seines Enums ist, gibt der Prüfer dem Lauf mit, wie die Typen ([[54-types]]).

```python
FIRST_CASE = 'first-case'


def first_cases(trees):
    """(FIRST_CASE, name of a case) -> the first case of its enum, as defenum writes it."""
    return {(FIRST_CASE, c): next(iter(cases)) for tree, cases in defined(trees).enums.values() for c in cases}


TYPED.append(first_cases)


def neutral(r, run):
    """The neutral value of the texel type of a raster (RASTER-44): of an enum its first case."""
    texel = r.texels[0]
    return Case(run.types[(FIRST_CASE, texel.name)], ()) if isinstance(texel, Case) else type(texel)()
```
