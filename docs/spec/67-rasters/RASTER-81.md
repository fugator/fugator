---
type: rule
id: RASTER-81
title: "Die Komponente eines Rasters"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-81 Die Komponente eines Rasters

> Eine Komponente eines Rasters aus Vektoren oder Farben ist das Raster dieser Komponente.

TODO

## Modell

```python
def field_of_raster(value, name):
    """The raster of this field of each texel, of a record too (RASTER-08)."""
    return raster(value.size, [field_of(texel, name) for texel in value.texels]) if isinstance(value, Raster) else None


FIELDS.append(field_of_raster)
```
