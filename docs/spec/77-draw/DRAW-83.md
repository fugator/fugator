---
type: rule
id: DRAW-83
title: "Der Anteil an einem Strich ohne Länge"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-83 Der Anteil an einem Strich ohne Länge

> Hat die Kurve eines Strichs die Länge 0, ist der Anteil an ihrer Länge 0.

Satz N69 aus dem Nachtrag vom 20.12.2026, 22:50 UTC ([[ADR-0094]], P20). Das gilt für `u` in `:offset` ([[DRAW-61]]) und für `.u` ([[DRAW-66]]): Ein Strich ohne Länge liegt ganz an seinem Anfang. Ein Tippen mit dem Stift in der Mitte von 2 × 2, mit der Breite 2.0 ein Kreis vom Halbmesser eines Texels um die gemeinsame Ecke der vier Texel: Er deckt in jedem 13 der 16 Probepunkte, alle außer den drei, die von der Ecke weiter als 1 entfernt liegen, und Grün aus `.u` ist 0:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (let [p (vec2 0.0 0.0)] (draw-strokes [(Spur :curve (curve [p p p p]) :width 2.0 :color (rgb 1.0 1.0 1.0))] :fragment (fn [f s] (rgb 1.0 f.u 0.0))))''', 2, 2, None)
'2x2[(0.8125 0.0 0.0 0.8125);(0.8125 0.0 0.0 0.8125)|(0.8125 0.0 0.0 0.8125);(0.8125 0.0 0.0 0.8125)]'
```

Mit `:offset` bekommt jeder Punkt eines solchen Strichs den Anteil 0; einer, der `u` teilt, teilt durch 1:

```pycon
>>> tipp = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (let [p (vec2 0.0 0.0)] (draw-strokes [(Spur :curve (curve [p p p p]) :width 1.0 :color (rgb 1.0 1.0 1.0))]{}))'''
>>> picture(tipp.format(' :offset (fn [s p u] (/ 0.5 (+ u 1.0)))'), 4, 4) == picture(tipp.format(''), 4, 4)
True
```

## Modell

```python
def share(length, total):
    """The share of a length in the length of the whole curve; 0 where that is 0 (DRAW-83)."""
    return 0.0 if total == 0.0 else f_div(length, total)
```
