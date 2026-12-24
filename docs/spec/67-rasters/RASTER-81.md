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

Satz N15 zu Punkt P1 ([[ADR-0111]], ohne Karte), wie das Feld eines Rasters aus Records ([[RASTER-08]]):

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [t (generate (rel 1.0) (fn [p] (vec2 p.uv.x 2.0)))]
  t.x)
```

```fuga clean value=2x1[0;1] size=2x1
(let [t (generate (rel 1.0) (fn [p] p.px))]
  t.x)
```

Der Kanal einer Farbe ist eine `Float`, vormultipliziert ([[LIB-42]]) und in 16 Bit, wie die Farbe im Bild liegt ([[RASTER-50]]):

```fuga clean value=2x1[0.0999755859375;0.0999755859375] size=2x1
(let [t (generate (rel 1.0) (fn [p] (rgb 0.1 0.2 0.3)))]
  t.r)
```

```fuga clean value=2x1[0.5;0.5] size=2x1
(let [t (generate (rel 1.0) (fn [p] (rgba 1.0 1.0 1.0 0.5)))]
  t.g)
```

Dasselbe gilt mit null Dimensionen:

```fuga clean value=gpu[0.25] size=2x1
(let [t (generate (rel 1.0) (fn [p] p.uv))
      v (texel t (ivec2 0 0))]
  v.x)
```

Eine Komponente, die der Texel nicht hat, ist `E-TYP-11`, wie bei jedem Wert:

```fuga finding=E-TYP-11@2 size=2x1
(let [t (generate (rel 1.0) (fn [p] p.uv))]
  t.z)
```

```fuga finding=E-TYP-11@2 size=2x1
(let [r (generate (rel 1.0) (fn [p] 1.0))]
  r.x)
```

Steht im Raster ein Fehler, so ist die Komponente, die es gibt, kein zweiter:

```fuga finding=E-TYP-09@1 size=2x1
(let [b (fill (rel 1.0) (+ 1 true))]
  b.r)
```

## Modell

```python
def field_of_raster(value, name, run):
    """The raster of this field of each texel, of a record too (RASTER-08)."""
    return raster(value.size, [field_of(texel, name, run) for texel in value.texels]) if isinstance(value, Raster) else None


FIELDS.append(field_of_raster)
```
