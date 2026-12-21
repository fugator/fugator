---
type: rule
id: RASTER-33
title: "Aggregate liefern das Raster mit null Dimensionen"
status: decided
source: "E9 Regel 1"
decisions:
  - "[[ADR-0058]]"
---
# RASTER-33 Aggregate liefern das Raster mit null Dimensionen

> Aggregate liefern das Raster mit null Dimensionen.

Der Satz aus E9 Regel 1, wörtlich ([[ADR-0058]], Z1.19). Der Mittelwert über `a` ist ein Wert auf der GPU, und er passt zu jedem Raster ([[RASTER-26]]):

```fuga clean value=2x2[3.5;4.5|5.5;6.5] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (+ a (mean a :else 0.0)))
```

Ein Aggregat über eine Sammlung der CPU bleibt ein Wert der CPU:

```fuga clean value=3
(sum [1 2])
```

Bei 1 × 1 hat das Raster einen Texel, und die Summe ist sein Wert:

```fuga clean value=gpu[1.0] size=1x1
(sum (generate (rel 1.0) (fn [p] 1.0)))
```

## Modell

```python
TEXELS = 'die Texel'      # the name under which an aggregate gets the texels of a raster; no name in Fuga looks like it


def over_raster(original):
    """An aggregate that takes a raster as well: over its texels, as a list (RASTER-55), its value one on the GPU; over a
    pool on the GPU likewise (GPU-61). The collection is computed once."""
    def aggregate(node, env, run):
        value = evaluate(node.items[1], env, run)
        on_gpu = isinstance(value, Raster) and value.size or isinstance(value, Pool) and value.gpu
        if isinstance(value, Raster) and value.size:
            known_texels(value, f'{node.items[0].text} in Zeile {node.line}')
            value = Items(value.texels)
        at = Atom(TEXELS, node.items[1].line, node.items[1].path)
        result = original(Seq(node.open, (node.items[0], at) + node.items[2:], node.line, node.path),
                          Env({**env.values, TEXELS: value}, env.places), run)
        return Raster((), (result,)) if on_gpu else result
    return aggregate


for head in AGGREGATES:
    FORMS[head] = over_raster(FORMS[head])
```
