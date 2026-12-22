---
type: rule
id: DATA-39
title: "`points`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-39 `points`

> `(points c)` ist die Liste der Eckpunkte der Kurve `c` in ihrer Reihenfolge.

Satz N68 zu P14 und Karte 6 ([[ADR-0112]]): die Eckpunkte, aus denen `(curve xs)` die Kurve gemacht hat, Anker und Griffe ([[DRAW-03]]).

```pycon
>>> show_value(run_program(read('(points (curve [(vec2 0.0 0.0) (vec2 1.0 0.0)]))'), 1)[0])
'[(0.0 0.0)|(1.0 0.0)]'
```

```fuga clean value=0
(count (points (curve (list Vec2))))
```

Eine Liste ist keine Kurve; wo sie statt eines einzelnen Werts steht, ist es `E-TYP-06` ([[COLL-03]]):

```fuga finding=E-TYP-06@1
(count (points [1 2]))
```

```fuga finding=E-TYP-09@1
(count (points 1))
```

Ein `fn` auf der CPU darf eine Kurve lesen, ein GPU-Körper nicht ([[GPU-39]]):

```fuga clean value=[2|2]
(let [k (curve [(vec2 0.0 0.0) (vec2 1.0 0.0)])]
  (for-each [i [1 2]] (count (points k))))
```

## Modell

```python
data_signature('points', [Con(CURVE, (T,))], LIST_T)


@form('points')
def eval_points(node, env, run):
    (c,) = library_values('points', node, env, run)
    return Items(c.vertices)
```
