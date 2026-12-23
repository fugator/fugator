---
type: rule
id: DRAW-89
title: "draw-strokes macht dasselbe Ziel wie draw"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# DRAW-89 `draw-strokes` macht dasselbe Ziel wie `draw`

> `draw-strokes` macht aus dem Wert von `:fragment` dasselbe Ziel wie `draw`.

Satz S6 aus F1 Teil 4 ([[ADR-0104]], Karte 1, „A: Wie bei draw“; beantwortet [[NR-01]]). Ein Strich ist eine Form wie ein Dreieck: Was je Pixel herauskommt, gibt bei beiden dasselbe Ziel ([[DRAW-37]], [[DRAW-38]], [[DRAW-84]] bis [[DRAW-88]]). Ein waagrechter roter Strich der Breite 1.0 quer durch die Mitte von 2 × 2 Texeln deckt in jedem Texel die Hälfte der Probepunkte. Gibt `:fragment` einen Record aus Farbe und Nässe, ist das Ziel ein Record aus Rastern; eine Zahl mischt mit `:over` wie mit `:replace` ([[DRAW-43]]), also 0.5 mal 0.5:

```fuga clean value=2x2[0.25;0.25|0.25;0.25] size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defrecord Lage (color Color) (wet Float))
(let [a (vec2 -1.0 0.0) b (vec2 1.0 0.0)
      g (draw-strokes [(Spur :curve (curve [a a b b]) :width 1.0 :color (rgb 1.0 0.0 0.0))]
          :fragment (fn [f s] (Lage :color s.color :wet 0.5)))]
  g.wet)
```

```pycon
>>> strich = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (defrecord Lage (color Color) (wet Float))
... (let [a (vec2 -1.0 0.0) b (vec2 1.0 0.0)]
...   (draw-strokes [(Spur :curve (curve [a a b b]) :width 1.0 :color (rgb 1.0 0.0 0.0))] :fragment {}))'''
>>> picture(strich.format('(fn [f s] (Lage :color s.color :wet 0.5))'), 2, 2)
'(:color 2x2[(0.5 0.0 0.0 0.5);(0.5 0.0 0.0 0.5)|(0.5 0.0 0.0 0.5);(0.5 0.0 0.0 0.5)] :wet 2x2[0.25;0.25|0.25;0.25])'
>>> picture(strich.format('(fn [f s] 0.5)'), 2, 2)
'2x2[0.25;0.25|0.25;0.25]'
>>> picture(strich.format('(fn [f s] (rgb 0.0 1.0 0.0))'), 2, 2, None)
'2x2[(0.0 0.5 0.0 0.5);(0.0 0.5 0.0 0.5)|(0.0 0.5 0.0 0.5);(0.0 0.5 0.0 0.5)]'
```

Was bei `draw` ein Fehler ist, ist es auch hier, etwa ein Feld, das kein Raster trägt ([[DRAW-86]]), und ein `Int` ohne `:replace` ([[DRAW-85]]):

```fuga finding=E-ZEICHNEN-08@4 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defrecord Innen (a Float))
(defrecord Aussen (i Innen))
(let [a (vec2 -1.0 0.0) b (vec2 1.0 0.0)] (draw-strokes [(Spur :curve (curve [a a b b]) :width 1.0 :color (rgb 1.0 0.0 0.0))] :fragment (fn [f s] (Aussen :i (Innen :a 1.0)))))
```

```fuga finding=E-ZEICHNEN-03@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(let [a (vec2 -1.0 0.0) b (vec2 1.0 0.0)] (draw-strokes [(Spur :curve (curve [a a b b]) :width 1.0 :color (rgb 1.0 0.0 0.0))] :fragment (fn [f s] 7)))
```

## Modell

Der Prüfer merkt sich den Typ des Werts von `:fragment` an jedem `draw` und an jedem `draw-strokes` ([[DRAW-21]], [[DRAW-54]]); die Regeln über das Ziel lesen beide. Ein Wert auf der GPU, etwa was `sample` aus einem Bild liest, ist dort ein Texel ([[GPU-79]]).

```python
def drawn_values(facts):
    """Each call of draw and of draw-strokes, with the type of the value of its :fragment."""
    t = typing(facts)
    return [(node, of_pixel(value, t)) for node, value in facts.notes.get('drawn', []) + facts.notes.get('stroked', [])]


def of_pixel(value, t):
    """The type of the value of a pixel: of a value on the GPU that of its texel, for :fragment is a GPU body (GPU-79)."""
    whole = seen(value, t)
    return seen(whole.args[0], t) if shape(whole) == 'GpuValue' else whole
```
