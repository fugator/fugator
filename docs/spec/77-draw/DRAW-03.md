---
type: rule
id: DRAW-03
title: "curve"
status: decided
decisions:
  - "[[ADR-0092]]"
---
# DRAW-03 `curve`

> `(curve xs)` ist die Kurve aus den Eckpunkten der Liste `xs` in ihrer Reihenfolge.

Satz N4, ohne die Form zwischen den Punkten, im Nachtrag vom 19.12.2026, 13:25 UTC ([[ADR-0092]]):

```fuga clean
(curve [(vec2 3.0 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0)])
```

```pycon
>>> show_value(run_ticks(read('(curve [(vec2 3.0 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0)])'), 1)[0][0])
'curve[(3.0 0.0)|(1.0 0.0)|(2.0 0.0)]'
```

Eine Kurve an einem Namen ist ein Wert wie jeder andere ([[DRAW-01]]):

```fuga clean value=1
(let [k (curve [(vec2 0.0 0.0) (vec2 1.0 1.0)])] 1)
```

Die leere Kurve, mit dem Typ ihres Eckpunkts aus der leeren Liste ([[COLL-60]]):

```fuga clean value=curve[]
(curve (list Vec2))
```

`xs` ist eine Liste; eine Zahl an ihrer Stelle ist ein Element, wo eine Sammlung erwartet wird ([[COLL-61]]), und `curve` nimmt ein Argument ([[DEFOP-34]]):

```fuga finding=E-TYP-07@1
(curve 1.0)
```

```fuga finding=E-AUFRUF-01@1
(curve [(vec2 0.0 0.0)] [(vec2 1.0 1.0)])
```

Was der Eckpunkt ist, legt die Liste fest; legt nichts ihn fest, ist es `E-TYP-01` ([[TYPE-13]]):

```fuga finding=E-TYP-01@1
(let [k (curve [])] 1)
```

Einen Wert auf der GPU sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]); wo er keine Liste ist, hält das Modell beim Rechnen an:

```fuga clean open=raster-signatures
(curve (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

## Modell

```python
@typer('curve')
def type_curve(node, t):
    def typed(args):
        vertex = t.var(node.line)
        t.expect(list_type(vertex), args[0], node.items[1], 'curve')
        vertex_built(vertex, node, t)
        return Con(CURVE, (vertex,))
    return library_typed('curve', node, t, 1, 1, typed)


@form('curve')
def eval_curve(node, env, run):
    (xs,) = library_values('curve', node, env, run)
    return Curve(tuple(elements(xs, node)))
```
