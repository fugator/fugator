---
type: rule
id: RASTER-10
title: "p.px und p.size"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-10 p.px und p.size

> `p.px` ist die Lage des Texels, ab 0 gezählt, und `p.size` die Größe des Rasters, in einer Textur als `IVec2`, in einem Volumen als `IVec3`.

Satz N8 zu P1 ([[ADR-0058]]). Bei 4 × 2 hat der letzte Texel `p.px` (3, 1), und `p.size` ist (4, 2):

```fuga clean value=4x2[0;1;2;3|0;1;2;3] size=4x2
(generate (rel 1.0) (fn [p] p.px.x))
```

```fuga clean value=4x2[0;0;0;0|1;1;1;1] size=4x2
(generate (rel 1.0) (fn [p] p.px.y))
```

```fuga clean value=4x2[4;4;4;4|4;4;4;4] size=4x2
(generate (rel 1.0) (fn [p] p.size.x))
```

```fuga clean value=4x2[2;2;2;2|2;2;2;2] size=4x2
(generate (rel 1.0) (fn [p] p.size.y))
```

In einem Volumen kommt `z` dazu:

```fuga clean value=1x1x2[0||1]
(generate (vox 1 1 2) (fn [p] p.px.z))
```

`p.px` und `p.size` als Ganzes sind Vektoren, `IVec2` oder `IVec3`; mit Vektoren rechnet das Modell nicht ([[RASTER-12]]). Ein Feld, das `p` nicht hat, und eine Richtung, die ein Vektor nicht hat, sagen die Typen:

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] p.tiefe))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] p.px.z))
```

## Modell

```python
def place_field(value, name, run):
    """The fields of p and the directions of a vector; None for every other value."""
    if isinstance(value, Place):
        if name in ('px', 'size'):
            return Vector(getattr(value, name))
        if name == ('uv' if len(value.size) == 2 else 'uvw'):
            return Vector(tuple(middle(i, n) for i, n in zip(value.px, value.size)))
        return None                                      # another field of p: the field path stops (20-expressions)
    if isinstance(value, Vector):
        if name not in 'xyz'[:len(value.components)] or len(name) != 1:
            not_modelled('raster-signatures', f'{show_value(value)} hat keine Richtung {name}')
        return value.components['xyz'.index(name)]


FIELDS.append(place_field)
```
