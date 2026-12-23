---
type: rule
id: DRAW-94
title: "Nur in ein Raster mit zwei Achsen"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-ZEICHNEN-09
---
# DRAW-94 Nur in ein Raster mit zwei Achsen

> `draw` und `draw-strokes` zeichnen nur in ein Raster mit zwei Achsen; eine Größe mit drei Achsen hinter `:size` oder ein Ziel aus `:into` mit drei Achsen ist `E-ZEICHNEN-09`.

Satz S11 aus F4 ([[ADR-0104]], ohne Karte; beantwortet [[NR-04]] mit Antwort 1). [[CAM-06]] bildet einen Punkt der Welt auf x und y des Ziels ab; eine dritte Achse nennt kein Satz. Der Befund steht in der Zeile des Aufrufs, wie `E-ZEICHNEN-02` ([[DRAW-23]]); die Dimension steht beim Übersetzen fest, denn sie folgt aus dem Typ der Größe ([[RASTER-04]]):

```fuga finding=E-ZEICHNEN-09@1
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :size (vox 2 2 1) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

```fuga finding=E-ZEICHNEN-09@1
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into (generate (vox 2 2 2) (fn [p] (rgba 0.0 0.0 0.0 0.0))) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Ebenso bei `draw-strokes`, und wo ein Name, eine Zelle oder `size-of` die Größe zeigt:

```fuga finding=E-ZEICHNEN-09@3
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(let [v (generate (vox 2 2 2) (fn [p] 0.0))]
  (draw-strokes (list Spur) :size (size-of v)))
```

Ebenso, wo das Ziel aus einer Zelle kommt; dort hält das Modell an, weil der Prüfer nicht sieht, was `prev` in die Zelle schreibt (Kasten `raster-signatures` in [[67-rasters]]), und den Befund zeigt die Regel selbst:

```pycon
>>> facts = gather(read('''(let [z (prev z (generate (vox 2 2 1) (fn [p] (rgba 0.0 0.0 0.0 0.0))))]
...   (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))'''))
>>> [(f.code, f.line) for f in RULES['DRAW-94'](facts)]
[('E-ZEICHNEN-09', 2)]
```

Mit zwei Achsen ist es gültig:

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :size (rel 1.0) :fragment (fn [f i] 1.0))
```

```pycon
>>> picture('(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :size (rel 1.0) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))', 2, 2)
'2x2[1.0;0.375|0.375;0.0]'
```

Wo der Text die Achsen nicht zeigt, etwa hinter einem Aufruf, hält das Modell an (Kasten `raster-signatures` in [[67-rasters]], [[DRAW-22]]):

```fuga clean open=raster-signatures size=2x2
(let [tief (fn [k] (generate (vox 2 2 2) (fn [p] 0.5)))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into (tief 1) :fragment (fn [f i] 1.0)))
```

## Modell

```python
@rule('DRAW-94')
def three_axes(facts):
    for node in calls_of(facts, lambda head: head in ('draw', 'draw-strokes')):
        options = {} if call_parts(node) is None else call_parts(node)[1]
        if ':size' in options and final_type(options[':size'], typing(facts)) == SIZES['Volume'] or ':into' in options and shown(options[':into'], facts) == 3:
            yield Finding('E-ZEICHNEN-09', node.line, f'{node.items[0].text} zeichnet nur in ein Raster mit zwei Achsen, nicht mit drei')
```
