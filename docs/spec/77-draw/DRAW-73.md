---
type: rule
id: DRAW-73
title: "fit-curve"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-73 `fit-curve`

> `(fit-curve xs :tolerance e)` ergibt eine Kurve aus Bezier-Stücken, deren Anker Eckpunkte von `xs` sind, der erste und der letzte eingeschlossen.

Satz N59 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]], F17 ersetzt). Deine Worte vom 19.12.2026, 12:46:34 UTC: „Dieser wird in den Raum projiziert und dann mittels CurveFit in eine Bezier Curve gefittet“. Das Beispiel des Nachtrags: drei Eckpunkte werden ein Stück mit den Ankern (0, 0) und (2, 0); seine Griffe liegen etwa bei (1.3333, 1.3333) und (0.6667, 1.3333), und bei t = 1/2 geht es durch (1, 1):

```pycon
>>> k = run_ticks(read('(fit-curve [(vec2 0.0 0.0) (vec2 1.0 1.0) (vec2 2.0 0.0)] :tolerance 0.1)'), 1, ())[0][0]
>>> show_value(k), show_value(point_on(k.vertices, 0.5))
('curve[(0.0 0.0)|(1.3333333730697632 1.3333333730697632)|(0.6666666269302368 1.3333333730697632)|(2.0 0.0)]', '(1.0 1.0)')
```

Die Eckpunkte von `xs` sind Eckpunkte einer Kurve ([[DRAW-06]]), und `:tolerance` ist eine `Float` in Einheiten der Welt:

```fuga finding=E-ZEICHNEN-01@1
(fit-curve [1.0 2.0] :tolerance 0.1)
```

```fuga finding=E-AUFRUF-01@1
(fit-curve [(vec2 0.0 0.0) (vec2 1.0 0.0)])
```

```fuga finding=E-TYP-09@1
(fit-curve [(vec2 0.0 0.0) (vec2 1.0 0.0)] :tolerance true)
```

Eine Kurve aus `fit-curve` zeichnet wie jede: Der Strich aus [[DRAW-53]], aus vier Punkten auf einer Geraden gefittet, ist ein gerades Stück und deckt dasselbe.

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (fit-curve [(vec2 -3.5 -0.5) (vec2 -1.0 -0.5) (vec2 1.0 -0.5) (vec2 3.5 -0.5)] :tolerance 0.01) :width 1.0 :color (rgb 1.0 1.0 1.0))])''', 8, 2)
'8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;0.9375]'
```

Einen Wert auf der GPU sieht der Prüfer an `:tolerance` nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(fit-curve [(vec2 0.0 0.0) (vec2 1.0 1.0) (vec2 2.0 0.0)] :tolerance (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

## Modell

```python
@typer('fit-curve')
def type_fit(node, t):
    parts = named_call('fit-curve', node, t, 1, (':tolerance',), ())
    if parts is None:
        return ANY
    (xs,), options = parts
    vertex = t.var(node.line)
    t.expect(list_type(vertex), type_of(xs, t), xs, 'fit-curve')
    vertex_built(vertex, node, t)
    t.expect(FLOAT, type_of(options[':tolerance'], t), options[':tolerance'], ':tolerance von fit-curve')
    return Con(CURVE, (vertex,))


@form('fit-curve')
def eval_fit(node, env, run):
    (xs,), options = call_parts(node)
    vertices, e = elements(evaluate(xs, env, run), node), evaluate(options[':tolerance'], env, run)
    return Curve(tuple(fitted(vertices, a_number(e, ':tolerance', node))))


def fitted(xs, e):
    """The vertices of the curve: without repeated places (DRAW-74); none or one left (DRAW-75); else the first, then
    for each piece its two handles and its last anchor (DRAW-76 to DRAW-81)."""
    kept = distinct(xs)
    if not kept:
        return []
    if len(kept) == 1:
        return [kept[0]] * 4
    out = [kept[0]]
    fit_section(kept, 0, len(kept) - 1, toward(kept[0], kept[1]), toward(kept[-1], kept[-2]), e, out)
    return out
```
