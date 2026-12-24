---
type: rule
id: RASTER-86
title: "Was rel, vox und size-of nehmen und geben"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-86 Was rel, vox und size-of nehmen und geben

> `rel` nimmt einen `Float`, `vox` drei `Int` und `size-of` eine Textur oder ein Volumen, und jedes gibt eine Größe.

Satz N20 zu Punkt P2 ([[ADR-0111]], ohne Karte). Was eine Größe ist, nehmen `generate`, `fill` und `:size` an `draw` ([[DRAW-22]]); einen Namen für ihren Typ schreibt kein Programm.

```fuga clean value=2x1 size=4x2
(rel 0.5)
```

```fuga clean value=2x1 size=2x1
(size-of (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean value=2x3x1
(size-of (generate (vox 2 3 1) (fn [p] 1.0)))
```

Die `1` in `(rel 1)` ist eine `Float` ([[NUM-08]]), ein Name an einer `Int` nicht ([[RASTER-18]]):

```fuga clean value=2x1 size=2x1
(rel 1)
```

```fuga finding=E-TYP-09@1 size=2x1
(let [k (floor-int 1.0)] (rel k))
```

```fuga finding=E-TYP-09@1
(vox 2.0 1 1)
```

```fuga finding=E-TYP-09@1
(vox 2147483648 1 1)
```

```fuga finding=E-TYP-09@1
(size-of 3)
```

```fuga finding=E-TYP-09@2 size=2x1
(let [m (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0)]
  (size-of m))
```

Eine Zahl auf der GPU ist dort `E-GPU-02` ([[RASTER-28]]) und nicht noch dazu `E-TYP-09`:

```fuga finding=E-GPU-02@2 size=2x1
(let [m (count (generate (rel 1.0) (fn [p] 1.0)))]
  (vox m 1 1))
```

Zwei Größen verschiedener Dimension haben zwei Typen:

```fuga finding=E-TYP-09@1 size=2x1
(if true (rel 1.0) (vox 2 1 1))
```

## Modell

```python
@raster_typer('rel', 'vox', 'pixels')
def type_size(node, t):
    """pixels takes two Int (RASTER-65). That a number of a size lies on the CPU, RASTER-28 says."""
    head = node.items[0].text
    for a in node.items[1:]:
        t.expect(FLOAT if head == 'rel' else INT, texel_view(type_of(a, t), t), a, head)
    return SIZES['Volume' if head == 'vox' else 'Texture']


@raster_typer('size-of')
def type_size_of(node, t):
    return by_raster(SIZES, type_of(node.items[1], t), AN_IMAGE, node, t, node.items[1])
```
