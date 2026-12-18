---
type: rule
id: LIB-32
title: "Die Felder eines Vektors"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-32 Die Felder eines Vektors

> Die Komponenten eines Vektors sind seine Felder `x`, `y` und, bei dreien, `z`.

Satz N32 zu P11 ([[ADR-0088]]). Ein anderes Feld ist `E-TYP-11`, wie bei einem Record ([[REC-04]]).

```fuga clean value=2.0
(let [v (vec2 1.0 2.0)] v.y)
```

```fuga finding=E-TYP-11@1
(let [v (vec2 1.0 2.0)] v.z)
```

## Modell

```python
def vector_field(whole, name, node, t):
    """The components of a vector are its fields x, y and, with three, z."""
    if isinstance(whole, Con) and whole.name in ('Vec2', 'Vec3', 'IVec2', 'IVec3'):
        kind, n = COMPONENTWISE[whole.name]
        return kind if name in 'xyz'[:n] and len(name) == 1 else None
    return None


FIELD_TYPES.append(vector_field)
```
