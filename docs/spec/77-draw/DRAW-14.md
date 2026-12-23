---
type: rule
id: DRAW-14
title: "Breite und Farbe am Eckpunkt"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-14 Breite und Farbe am Eckpunkt

> Hat der Eckpunkt einer Kurve das Feld `width` oder `color`, ist die Breite oder Farbe des Strichs an einem Punkt die des Elements mal der des Feldes dort, je Kanal, und hat das Element keine, die des Feldes.

Satz N55 ([[ADR-0094]], F16). Das Beispiel aus F16, mit Lagen und Breiten im Raum von [[CAM-08]]: Die Kurve aus `Breit` mit den Breiten 1.0 links und 3.0 rechts, mit `:width 0.5` am Element, auf 8 × 2. Die Breite des Strichs wächst von 0.5 auf 1.5, in der Mitte ist sie 1.0; die untere Zeile deckt er von der dritten Spalte an ganz, die obere nur rechts:

```pycon
>>> breit = '''(defrecord Breit (pos Vec2) (width Float))
... (defrecord Spur (curve (Curve Breit)) (width Float) (color Color))
... (let [a (Breit :pos (vec2 -3.5 -0.5) :width 1.0)
...       b (Breit :pos (vec2 3.5 -0.5) :width 3.0)]
...   (draw-strokes [(Spur :curve (curve [a a b b]) :width 0.5 :color (rgb 1.0 1.0 1.0))]))'''
>>> picture(breit, 8, 2)
'8x2[0.0;0.0;0.0;0.0;0.0;0.0625;0.25;0.25|0.375;0.5;0.875;1.0;1.0;1.0;1.0;1.0]'
```

Das Element ohne `width` und ohne Slot `:width`: Die Breite ist die des Feldes allein, 1.0 bis 3.0, und es ist kein Fehler ([[DRAW-57]]):

```pycon
>>> breit = '''(defrecord Breit (pos Vec2) (width Float))
... (defrecord Spur (curve (Curve Breit)) (width Float) (color Color))
... (let [a (Breit :pos (vec2 -3.5 -0.5) :width 1.0)
...       b (Breit :pos (vec2 3.5 -0.5) :width 3.0)]
...   (draw-strokes [(Spur :curve (curve [a a b b]) :width 0.5 :color (rgb 1.0 1.0 1.0))]))'''
>>> picture(breit.replace('(width Float) (color Color)', '(color Color)').replace(' :width 0.5', ''), 8, 2)
'8x2[0.0;0.1875;0.25;0.5;0.5625;0.75;0.875;1.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;1.0]'
```

Die Farbe je Kanal: Weiß am Element mal Rot am Eckpunkt ist Rot.

```pycon
>>> rot = '''(defrecord Bunt (pos Vec2) (color Color))
... (defrecord Spur (curve (Curve Bunt)) (width Float) (color Color))
... (let [a (Bunt :pos (vec2 -1.0 0.0) :color (rgb 1.0 0.0 0.0))
...       b (Bunt :pos (vec2 1.0 0.0) :color (rgb 1.0 0.0 0.0))]
...   (draw-strokes [(Spur :curve (curve [a a b b]) :width 1.0 :color (rgb 1.0 1.0 1.0))]))'''
>>> picture(rot, 2, 2, 'r'), picture(rot, 2, 2, 'g')
('2x2[0.5;0.5|0.5;0.5]', '2x2[0.0;0.0|0.0;0.0]')
```

Hat beides eine Farbe, ist es ihr Produkt je Kanal: (0.5, 1, 1) am Element mal (1, 0.5, 1) am Eckpunkt ist (0.5, 0.5, 1). Der Strich deckt jedes Texel zur Hälfte; Rot und Grün sind dort je 0.25, Blau 0.5:

```pycon
>>> bunt = '''(defrecord Bunt (pos Vec2) (color Color))
... (defrecord Spur (curve (Curve Bunt)) (width Float) (color Color))
... (let [a (Bunt :pos (vec2 -1.0 0.0) :color (rgb 1.0 0.5 1.0))
...       b (Bunt :pos (vec2 1.0 0.0) :color (rgb 1.0 0.5 1.0))]
...   (draw-strokes [(Spur :curve (curve [a a b b]) :width 1.0 :color (rgb 0.5 1.0 1.0))]))'''
>>> picture(bunt, 2, 2, 'r'), picture(bunt, 2, 2, 'g'), picture(bunt, 2, 2, 'b')
('2x2[0.25;0.25|0.25;0.25]', '2x2[0.25;0.25|0.25;0.25]', '2x2[0.5;0.5|0.5;0.5]')
```

## Modell

```python
def field_at(vertex, name):
    """A field of a vertex that is a record, None where it has none."""
    return dict(vertex.fields).get(name) if isinstance(vertex, Record) else None


def width_at(element, vertex):
    field = field_at(vertex, 'width')
    return element if field is None else field if element is None else f_mul(element, field)


def color_at(element, vertex):
    field = field_at(vertex, 'color')
    if field is None:
        return element
    return field if element is None else Color(tuple(f_mul(a, b) for a, b in zip(element.channels, field.channels)))
```
