---
type: rule
id: RASTER-04
title: "Die Dimension folgt aus der Größe"
status: decided
source: "E9 Regel 1"
decisions:
  - "[[ADR-0058]]"
---
# RASTER-04 Die Dimension folgt aus der Größe

> Die Dimension folgt aus dem Typ der Größe (`(rel …)`, `(vox …)`).

Der Satz aus E9 Regel 1, wörtlich ([[ADR-0058]], Z1.18). `(rel …)` gibt eine Größe in zwei Dimensionen ([[RASTER-18]]), `(vox …)` eine in drei ([[RASTER-20]]), und `generate` liefert ein Raster mit so vielen Dimensionen, wie seine Größe hat:

```fuga clean value=2x1[1.0;1.0] size=2x1
(generate (rel 1.0) (fn [p] 1.0))
```

```fuga clean value=2x1x2[1.0;1.0||1.0;1.0]
(generate (vox 2 1 2) (fn [p] 1.0))
```

Zusammen in einem Texel-Operator ist das `E-GROESSE-01` ([[RASTER-26]]):

```fuga finding=E-GROESSE-01@3 size=2x1
(let [t (generate (rel 1.0) (fn [p] 1.0))
      v (generate (vox 4 4 4) (fn [p] 1.0))]
  (+ t v))
```

Eine Größe, die weder `(rel …)` noch `(vox …)` ist, nimmt `generate` nicht; was dann gilt, sagen die Typen:

```fuga clean open=raster-signatures
(generate 3 (fn [p] 1.0))
```

Ebenso ein Delegate, der nicht genau einen Parameter hat, der die Lage bekommt:

```fuga clean open=raster-signatures
(generate (vox 1 1 4) (fn [a p] p.uv.x))
```

```fuga clean open=raster-signatures
(generate (vox 1 1 4) (fn [] 1.0))
```

## Modell

```python
@form('generate')
def eval_generate(node, env, run):
    size, f = [evaluate(a, env, run) for a in call_parts(node)[0]]
    if isinstance(size, Items):
        open_question('NR-79', f'generate in Zeile {node.line} mit der Liste {show_value(size)} als Größe')
    if not isinstance(size, Size):
        not_modelled('raster-signatures', f'generate in Zeile {node.line} mit der Größe {show_value(size)}')
    if isinstance(f, Function) and len(fn_parts(f.node)[0]) != 1:
        not_modelled('raster-signatures', f'generate in Zeile {node.line} mit einem Delegate, der nicht einen Parameter hat')
    texels = tuple(texel_value(call(f, [Place(px, size.dims)], run, node), node) for px in positions(size.dims))
    return Raster(size.dims, texels)


def positions(size):
    """The places of a raster of this size in the order of the rows (RASTER-55): x within a row, then y, then z."""
    return [tuple(reversed(t)) for t in itertools.product(*[range(n) for n in reversed(size)])]
```
