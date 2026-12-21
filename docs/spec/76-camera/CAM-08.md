---
type: rule
id: CAM-08
title: "Die Kamera ohne Angabe"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# CAM-08 Die Kamera ohne Angabe

> Ohne `:camera` zeichnet `draw` mit der Kamera, die aus (0, 0, 8) auf (0, 0, 0) blickt, mit (0, 1, 0) als `up`, k = 1/4, `near` 0.01 und `far` 1000.0.

Satz N7 in der Antwort B auf Karte K7, „B: Mitte im Ursprung, y oben“ ([[ADR-0094]]). Die Höhe des Bildes geht von y = −1 unten bis y = 1 oben, die Breite auf 16:9 von x = −16/9 bis 16/9, der Ursprung liegt in der Mitte. Sie braucht weder `tan` noch eine Wurzel. Das Beispiel der Karte: ein Strich von (0.25, 0.5) bis (1.5, 0.5) mit der Breite 0.25 auf 16 × 9 liegt im Viertel oben rechts, 1,125 Texel dick:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 0.25 0.5) (vec2 0.25 0.5) (vec2 1.5 0.5) (vec2 1.5 0.5)]) :width 0.25 :color (rgb 1.0 1.0 1.0))])''', 16, 9)
'16x9[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0625;0.25;0.25;0.25;0.25;0.25;0.25;0.0625|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.3125;0.75;0.75;0.75;0.75;0.75;0.75;0.1875|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```

Sie hängt nicht an der Breite des Ziels: Ein breiteres Ziel zeigt links und rechts mehr, die Mitte bleibt (P15). Derselbe Punkt bei (0, 0) mit Breite 1.0 liegt auf 4 × 4 wie auf 8 × 4 in der Mitte:

```pycon
>>> punkt = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (let [p (vec2 0.0 0.0)] (draw-strokes [(Spur :curve (curve [p p p p]) :width 1.0 :color (rgb 1.0 1.0 1.0))]))'''
>>> picture(punkt, 4, 4)
'4x4[0.0;0.0;0.0;0.0|0.0;0.8125;0.8125;0.0|0.0;0.8125;0.8125;0.0|0.0;0.0;0.0;0.0]'
```

## Modell

```python
CANVAS = View((0.0, 0.0, 8.0), (0.0, 0.0, -1.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), 0.25, UNNAMED['near'], UNNAMED['far'])


def view_for(camera, node):
    """The view draw computes with: the canvas without :camera (CAM-08), else that of the camera (DRAW-46)."""
    return CANVAS if camera is None else view_of(camera, node)
```
