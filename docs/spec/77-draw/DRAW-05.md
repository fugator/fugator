---
type: rule
id: DRAW-05
title: "over"
status: decided
decisions:
  - "[[ADR-0092]]"
---
# DRAW-05 `over`

> `(over unten oben)` legt `oben` über `unten`, je Kanal oben + unten·(1 − oben.a); über Rastern Texel für Texel.

Satz N37 mit P11 ([[ADR-0092]]). Eine Farbe speichert ihre Kanäle mit der Deckkraft multipliziert ([[RASTER-53]]); `(rgba 1.0 0.0 0.0 0.5)` ist (0.5, 0.0, 0.0, 0.5). Über Blau gelegt gibt das je Kanal 0.5 + 0.0·0.5, 0.0 + 0.0·0.5, 0.0 + 1.0·0.5 und 0.5 + 1.0·0.5, also (0.5, 0.0, 0.5, 1.0):

```fuga clean value=true
(= (over (rgb 0.0 0.0 1.0) (rgba 1.0 0.0 0.0 0.5))
   (rgba 0.5 0.0 0.5 1.0))
```

```fuga clean value=0.5
(let [c (over (rgb 0.0 0.0 1.0) (rgba 1.0 0.0 0.0 0.5))] c.b)
```

Ein deckendes `oben` verdeckt `unten` ganz, ein durchsichtiges lässt es, wie es ist:

```fuga clean value=true
(= (over (rgb 0.0 0.0 1.0) (rgb 0.0 1.0 0.0)) (rgb 0.0 1.0 0.0))
```

```fuga clean value=true
(= (over (rgb 0.0 0.0 1.0) (rgba 1.0 1.0 1.0 0.0)) (rgb 0.0 0.0 1.0))
```

Beide Argumente sind Farben, und es sind zwei ([[DEFOP-34]]):

```fuga finding=E-TYP-09@1
(over 1.0 (rgb 0.0 0.0 1.0))
```

```fuga finding=E-AUFRUF-01@1
(over (rgb 0.0 0.0 1.0))
```

Bei der falschen Zahl bleibt es bei diesem einen Fehler, auch wo nichts den Typ eines Arguments festlegt ([[TYPE-13]]):

```fuga finding=E-AUFRUF-01@1
(over [])
```

Ein Raster aus Farben kennt das Modell nicht, denn ein Texel ist dort eine Zahl oder ein `Bool` ([[RASTER-09]]); über einem Raster hält es an (Kasten `texel-types` in [[64-collections]]):

```fuga clean open=texel-types size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (over a (rgb 0.0 0.0 1.0)))
```

Kommt beim Rechnen etwas an, das keine Farbe ist, hält das Modell an:

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (over p (rgb 0.0 0.0 1.0))))
```

```fuga clean open=raster-signatures
(over (rgb 0.0 0.0 1.0) (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

## Modell

```python
@typer('over')
def type_over(node, t):
    args = [type_of(a, t) for a in node.items[1:]]
    if len(args) != 2:
        t.report('E-AUFRUF-01', node.line, f'over mit {len(args)} Argumenten')
        t.give_up(*args)
        return ANY
    if any(is_raster(seen(a, t)) for a in args):
        leave_open(t.facts, 'texel-types', f'over über einem Raster in Zeile {node.line}: ein Raster aus Color')
        return ANY
    for a in args:
        t.expect(COLOR, a, node.line, 'over')
    return COLOR


WANTED['over'] = (COLOR, COLOR)


@form('over')
def eval_over(node, env, run):
    """oben + unten·(1 − oben.a), channel by channel, in Float (NUM-11)."""
    unten, oben = library_values('over', node, env, run)
    rest = BASE['-'](1.0, oben.channels[3])
    return Color(tuple(BASE['+'](o, BASE['*'](u, rest)) for u, o in zip(unten.channels, oben.channels)))
```
