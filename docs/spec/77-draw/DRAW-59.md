---
type: rule
id: DRAW-59
title: "Die Ebenen der Slots von draw-strokes"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-59 Die Ebenen der Slots von `draw-strokes`

> `:width (fn [s] …)`, `:color (fn [s] …)` und `:grow (fn [s] …)` rechnen je Instanz auf der CPU, `:offset (fn [s p u] …)` je Eckpunkt und `:fragment (fn [f s] …)` je Pixel.

Satz N41, aus N32 von [[ADR-0092]] ([[ADR-0094]], F6 ohne Karte). `:curve` und `:id` ersetzen Felder wie `:width` und `:color` ([[DRAW-55]]) und rechnen wie sie je Instanz auf der CPU; das nennt [[ADR-0094]] als Verfeinerung. Ein Slot auf der CPU ist kein GPU-Körper ([[DRAW-31]]) und darf eine Liste lesen; das Beispiel aus dem Nachtrag vom 19.12.2026, 13:41 UTC, mit `fold` statt `first`, das eine `Option` gibt:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (color Color))
... (let [breiten [0.5 0.5]]
...   (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :color (rgb 1.0 1.0 1.0))]
...     :width (fn [s] (fold 0.0 breiten (fn [a b] (+ a b))))))''', 8, 2)
'8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;0.9375]'
```

`:fragment` ist ein GPU-Slot; eine Liste, deren Länge nicht feststeht, ist dort `E-GPU-04` ([[GPU-41]]), und eine Kurve ist `E-GPU-03` ([[GPU-24]]):

```fuga finding=E-GPU-04@3 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(let [breiten (append [0.5] [0.5])]
  (draw-strokes (list Spur) :fragment (fn [f s] (rgb (fold 0.0 breiten (fn [a b] (+ a b))) 0.0 0.0))))
```

```fuga finding=E-GPU-03@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list Spur) :fragment (fn [f s] (let [k s.curve] f.color)))
```

Die Typen der Slots: `:grow` gibt eine `Float`, `:offset` bekommt das Element, die Lage als `Vec2` und den Anteil als `Float` und gibt eine `Float`; `:fragment` bekommt `f` ([[DRAW-65]]) und das Element.

```fuga finding=E-TYP-09@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list Spur) :grow (fn [s] true))
```

Der Slot `:pose` rechnet ebenso je Instanz auf der CPU ([[POSE-23]], [[ADR-0105]]):

```pycon
>>> SLOTS['draw-strokes'] == {':curve': 'cpu', ':width': 'cpu', ':color': 'cpu', ':id': 'cpu', ':grow': 'cpu', ':offset': 'vertex', ':fragment': 'pixel', ':pose': 'cpu'}
True
```

## Modell

```python
SLOTS['draw-strokes'] = {':curve': 'cpu', ':width': 'cpu', ':color': 'cpu', ':id': 'cpu', ':grow': 'cpu',
                         ':offset': 'vertex', ':fragment': 'pixel'}


def type_stroke_slots(typed, element, value, node, t):
    """:grow gives a Float for the element; :offset a Float for the element, a place and a share; :fragment the value
    of a pixel for f and the element; without :fragment the value is the colour of the stroke (DRAW-69)."""
    if ':grow' in typed:
        t.expect(fn_type([element], FLOAT), typed[':grow'], node.line, ':grow von draw-strokes')
    if ':offset' in typed:
        t.expect(fn_type([element, VEC2, FLOAT], FLOAT), typed[':offset'], node.line, ':offset von draw-strokes')
    if ':fragment' in typed:
        t.expect(fn_type([STROKE_POINT, element], value), typed[':fragment'], node.line, ':fragment von draw-strokes')
    else:
        t.expect(value, COLOR, node.line, 'die Farbe des Strichs, der Wert ohne :fragment')
```
