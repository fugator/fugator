---
type: rule
id: MODEL-37
title: "Wo das Bild auf der Haut liegt"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-37 Wo das Bild auf der Haut liegt

> `(sample bild e.uv :edge :wrap)` ist die Farbe, die das Bild des Teils nach der Datei an der Ecke e hat, wobei sich jedes Bild außerhalb von 0 bis 1 wiederholt, auch wenn die Datei es anders sagt; fehlen die Stellen in der Datei, ist `uv` (0, 0).

Satz N37 ([[ADR-0200]]). glTF und FBX wiederholen ein Bild außerhalb von 0 bis 1, `sample` ohne `:edge` nicht ([[RASTER-42]]). Hier ist es links schwarz und rechts weiß; eine Ecke mit u = 1.25 liest die Mitte des linken Texels, wie eine mit u = 0.25:

```fuga clean value=[gpu[0.0]|gpu[0.0]|gpu[1.0]] size=2x1
(let [bild (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (rgb 0.0 0.0 0.0) (rgb 1.0 1.0 1.0))))
      rot  (fn [u] (let [c (sample bild (vec2 u 0.5) :edge :wrap)] c.r))]
  [(rot 0.25) (rot 1.25) (rot 1.75)])
```

Manche Datei in glTF hält ihr Bild am Rand fest oder spiegelt es dort; auch sie wiederholt es hier. FBX zählt v von unten, `sample` von oben ([[RASTER-13]]); der Host dreht es um:

```pycon
>>> spot((0.25, 0.75), True), spot((0.25, 0.75), False), spot(None, True)
((0.25, 0.25), (0.25, 0.75), (0.0, 0.0))
```

## Modell

```python
def spot(uv, from_below):
    """The uv of a corner; None: the file says none; from_below: does the file count v from the bottom of the picture?"""
    if uv is None:
        return (0.0, 0.0)
    return (uv[0], 1.0 - uv[1]) if from_below else uv
```
