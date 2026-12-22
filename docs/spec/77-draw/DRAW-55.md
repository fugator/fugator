---
type: rule
id: DRAW-55
title: "Felder nach Namen"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-55 Felder nach Namen

> Ein Zeichen-Operator der Bibliothek liest von einem Element die Felder, die seine Signatur nennt, und ein Slot gleichen Namens ersetzt das Feld.

Satz N38, aus N29 von [[ADR-0092]] ([[ADR-0094]], Karte K4, „A: Felder nach Namen“). Das Beispiel der Karte: `Spur` mit den Feldern `curve`, `width` und `color` zeichnet, ohne dass das Programm sie nennt; ein Slot `:width` ersetzt das Feld `width`, hier durch die doppelte Breite, die die untere Zeile von 8 × 2 und die obere zur Hälfte deckt ([[DRAW-53]]):

```pycon
>>> spur = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]{})'''
>>> picture(spur.format(''), 8, 2), picture(spur.format(' :width (fn [s] (* 2.0 s.width))'), 8, 2)
('8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;0.9375]', '8x2[0.5;0.5;0.5;0.5;0.5;0.5;0.5;0.5|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0]')
```

Wer sein Feld anders nennt, gibt es mit dem Slot:

```pycon
>>> spur = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))])'''
>>> picture('''(defrecord Linie (kurve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Linie :kurve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]
...   :curve (fn [s] s.kurve))''', 8, 2) == picture(spur, 8, 2)
True
```

Ebenso ersetzt ein Slot `:pose` das Feld `pose` ([[POSE-22]], [[ADR-0105]]): Das Feld legt den Strich doppelt so weit weg, der Slot holt ihn zurück:

```pycon
>>> spur = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color) (pose Pose))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0) :pose (pose :pos (vec3 0.0 0.0 -8.0)))]{})'''
>>> picture(spur.format(''), 8, 2), picture(spur.format(' :pose (fn [s] (pose))'), 8, 2)
('8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.5;0.5;0.5;0.5;0.0;0.0]', '8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;0.9375]')
```

## Modell

```python
def stroke_field(s, name, options, run, node):
    """What draw-strokes reads of an element by name: the slot of that name, else the field; None where neither is."""
    word = ':' + name
    return slot_value(options, word, [s], run, node) if word in options else field_at(s, name)
```
