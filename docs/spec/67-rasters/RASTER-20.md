---
type: rule
id: RASTER-20
title: "Eine Seite von vox unter 1 zählt wie 1"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-20 Eine Seite von vox unter 1 zählt wie 1

> In `(vox x y z)` zählt eine Seite unter 1 wie 1.

Satz N21 zu P7 ([[ADR-0058]]). `(vox 0 4 4)` ist 1 × 4 × 4; so hat jedes Raster mindestens einen Texel:

```fuga clean value=1x4x4
(vox 0 4 4)
```

```fuga clean value=2x1x3
(vox 2 -5 3)
```

Die Seiten sind `Int`; ein `Float` nehmen die Typen nicht an:

```fuga clean open=raster-signatures
(vox 2.0 1 1)
```

## Modell

```python
@form('vox')
def eval_vox(node, env, run):
    sides = [evaluate(a, env, run) for a in node.items[1:]]
    if not all(is_int(n) for n in sides):
        not_modelled('raster-signatures', f'{node.items[0].text} in Zeile {node.line} mit {", ".join(show_value(n) for n in sides)}')
    return Size(tuple(max(1, n) for n in sides))
```
