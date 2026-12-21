---
type: rule
id: DRAW-47
title: "Die Tiefe der Probepunkte"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-47 Die Tiefe der Probepunkte

> Mit `:depth true` hat jeder Probepunkt eine Tiefe, anfangs `far` oder die Tiefe des Ziels, und eine Form mischt nur in einen Probepunkt, an dem ihre Tiefe kleiner ist, und gibt ihm dann ihre.

Satz N34 ([[ADR-0094]], Karte K9). Die Tiefe eines Dreiecks an einem Probepunkt ist die, bei der sein Strahl die Ebene des Dreiecks trifft ([[CAM-07]]). Die zwei Dreiecke aus [[DRAW-42]] mit `:depth true`: Das blaue liegt bei z = 1 näher an der Kamera, Tiefe 7, und das rote dahinter mischt nicht.

```pycon
>>> zwei = '''(defrecord Ecke (pos Vec3) (color Color))
... (let [blau (rgb 0.0 0.0 1.0) rot (rgb 1.0 0.0 0.0)]
...   (draw (mesh [(Ecke :pos (vec3 -4.0 -4.0 1.0) :color blau) (Ecke :pos (vec3 8.0 -4.0 1.0) :color blau) (Ecke :pos (vec3 -4.0 8.0 1.0) :color blau)
...                (Ecke :pos (vec3 -4.0 -4.0 0.0) :color rot) (Ecke :pos (vec3 8.0 -4.0 0.0) :color rot) (Ecke :pos (vec3 -4.0 8.0 0.0) :color rot)])
...     :depth true))'''
>>> picture(zwei, 2, 2)
'(:depth 2x2[7.0;7.0|7.0;7.0] :color 2x2[(0.0 0.0 1.0 1.0);(0.0 0.0 1.0 1.0)|(0.0 0.0 1.0 1.0);(0.0 0.0 1.0 1.0)])'
```

Bei gleicher Tiefe bleibt der frühere: „kleiner“, nicht „kleiner oder gleich“.

```pycon
>>> gleich = '''(defrecord Ecke (pos Vec2) (color Color))
... (let [blau (rgb 0.0 0.0 1.0) rot (rgb 1.0 0.0 0.0)]
...   (draw (mesh [(Ecke :pos (vec2 -1.0 1.0) :color blau) (Ecke :pos (vec2 1.0 1.0) :color blau) (Ecke :pos (vec2 -1.0 -1.0) :color blau)
...                (Ecke :pos (vec2 -1.0 1.0) :color rot) (Ecke :pos (vec2 1.0 1.0) :color rot) (Ecke :pos (vec2 -1.0 -1.0) :color rot)])
...     :depth true))'''
>>> picture(gleich, 2, 2)
'(:depth 2x2[8.0;8.0|8.0;1000.0] :color 2x2[(0.0 0.0 1.0 1.0);(0.0 0.0 0.375 0.375)|(0.0 0.0 0.375 0.375);(0.0 0.0 0.0 0.0)])'
```

## Modell

```python
def nearer(canvas, k, n, covering, e):
    """Does the shape mix into the probe n of the texel k? Without :depth always; with :depth only where its depth,
    the smallest of the parts that cover the probe (DRAW-58), is smaller than the probe's, which it then takes."""
    if canvas.depths is None:
        return True
    d = min(part.depth(e) for part in covering)
    if not d < canvas.depths[k][n]:
        return False
    canvas.depths[k][n] = d
    return True
```
