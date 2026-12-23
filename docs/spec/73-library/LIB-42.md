---
type: rule
id: LIB-42
title: "Die Kanäle einer Farbe"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-42 Die Kanäle einer Farbe

> Die Felder `r`, `g`, `b` und `a` einer Farbe sind ihre gespeicherten, vormultiplizierten Kanäle.

Satz N42 zu P13 ([[ADR-0088]]); `rgba` multipliziert selbst ([[RASTER-53]]).

```fuga clean value=0.5
(let [c (rgba 1.0 0.0 0.0 0.5)] c.r)
```

```fuga finding=E-TYP-11@1
(let [c (rgb 1.0 0.0 0.0)] c.x)
```

## Modell

```python
def color_field(whole, name, node, t):
    return FLOAT if whole == COLOR and name in ('r', 'g', 'b', 'a') else None


FIELD_TYPES.append(color_field)
FIELDS.append(lambda value, name, run: value.channels['rgba'.index(name)] if isinstance(value, Color) and name in ('r', 'g', 'b', 'a') else None)
```
