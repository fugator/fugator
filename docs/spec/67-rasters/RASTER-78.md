---
type: rule
id: RASTER-78
title: "Texel-Typen"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-78 Texel-Typen

> Texel-Typen sind `Int`, `Float`, `Bool`, `Vec2`, `Vec3`, `IVec2`, `IVec3`, `Color`, Enums ohne Payload und Records, deren Felder alle Texel-Typen sind.

TODO

## Modell

```python
TEXEL_TYPES.extend([INT, FLOAT, BOOL, *(Con(name) for name in ('Vec2', 'Vec3', 'IVec2', 'IVec3', 'Color'))])
```
