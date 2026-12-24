---
type: rule
id: NATIVE-18
title: "Eine andere Größe des Bildes"
status: decided
implementation: "`resized` in [[RASTER-58]]; eine Bezugsgröße, die sich im Lauf ändert, kennt das Modell nicht ([[RASTER-76]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-18 Eine andere Größe des Bildes

> Ändert sich die Größe eines Rasters, wird jedes, das `delay` hält, umgerechnet wie das in einer Zelle.

Satz N18 zu P5 ([[ADR-0131]]). Die Größe eines Rasters in einer Zelle ändert sich ohne Swap nur, wenn sich die Bezugsgröße ihrer Island ändert ([[RASTER-76]]), etwa weil jemand das Fenster größer zieht; dann rechnet [[RASTER-58]] es um. `delay` hält viele, und alle werden umgerechnet. Ein Lauf des Modells hat eine Bezugsgröße ([[RASTER-15]]); darum zeigt nur die Funktion aus [[RASTER-58]], was mit jedem geschieht:

```pycon
>>> held = [Raster((2, 1), (0.0, 1.0)), Raster((2, 1), (0.5, 0.5))]
>>> print(*[resized(r, (4, 1)) for r in held])
4x1[0.0;0.25;0.75;1.0] 4x1[0.5;0.5;0.5;0.5]
```

Hat `x` nur deshalb eine andere Größe, weil der Text sie ändert, behält jedes gehaltene Bild die seine:

```fuga clean value=2x1,2x1,2x1,4x1 size=4x1
(let [t (+ (prev t 0) 1)]
  (size-of (delay (fill (rel (if (< t 3) 0.5 1.0)) 1.0) 0.02)))
```
