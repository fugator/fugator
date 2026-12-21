---
type: rule
id: DRAW-58
title: "Gleiche Id, ein Strich"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-58 Gleiche Id, ein Strich

> Elemente mit gleichem `id` sind ein Strich: Jeder Probepunkt, den eines ihrer Stücke deckt, mischt einmal, mit der Farbe des letzten Stücks, das ihn deckt, an der Stelle des ersten Stücks in der Reihenfolge.

Satz N40, aus N31 von [[ADR-0092]] ([[ADR-0094]], Karte K3, „B: Gleiche Id, ein Strich“). Das Beispiel der Karte: zwei Stücke eines Strichs, die sich an der Naht bei x = 0 überdecken, weiß mit der Deckkraft 0.5, auf 8 × 2. Mit gleichem `id` ist die Naht nicht dichter; mit verschiedenem mischen die Probepunkte an der Naht zweimal, 0.296875 statt 0.25 in den Spalten 3 und 4:

```pycon
>>> stuecke = '''(defrecord Spur (id Int) (curve (Curve Vec2)) (width Float) (color Color))
... (let [a (vec2 -3.0 0.0) b (vec2 0.0 0.0) c (vec2 3.0 0.0) halb (rgba 1.0 1.0 1.0 0.5)]
...   (draw-strokes [(Spur :id 1 :curve (curve [a a b b]) :width 1.0 :color halb) (Spur :id {} :curve (curve [b b c c]) :width 1.0 :color halb)]))'''
>>> picture(stuecke.format(1), 8, 2), picture(stuecke.format(2), 8, 2)
('8x2[0.09375;0.25;0.25;0.25;0.25;0.25;0.25;0.09375|0.09375;0.25;0.25;0.25;0.25;0.25;0.25;0.09375]', '8x2[0.09375;0.25;0.25;0.296875;0.296875;0.25;0.25;0.09375|0.09375;0.25;0.25;0.296875;0.296875;0.25;0.25;0.09375]')
```

Die Farbe des letzten Stücks, das den Probepunkt deckt: an der Naht Blau über Rot, sonst jedes in seiner Farbe. Mit `:depth true` hat die Gruppe in jedem Probepunkt die kleinste Tiefe ihrer Stücke, die ihn decken ([[DRAW-47]]).

```pycon
>>> zwei = '''(defrecord Spur (id Int) (curve (Curve Vec2)) (width Float) (color Color))
... (let [a (vec2 -3.0 0.0) b (vec2 0.0 0.0) c (vec2 3.0 0.0)]
...   (draw-strokes [(Spur :id 1 :curve (curve [a a b b]) :width 1.0 :color (rgb 1.0 0.0 0.0)) (Spur :id 1 :curve (curve [b b c c]) :width 1.0 :color (rgb 0.0 0.0 1.0))]))'''
>>> picture(zwei, 8, 2, 'r'), picture(zwei, 8, 2, 'b')
('8x2[0.1875;0.5;0.5;0.3125;0.0;0.0;0.0;0.0|0.1875;0.5;0.5;0.3125;0.0;0.0;0.0;0.0]', '8x2[0.0;0.0;0.0;0.1875;0.5;0.5;0.5;0.1875|0.0;0.0;0.0;0.1875;0.5;0.5;0.5;0.1875]')
```

An der Stelle des ersten Stücks: Ein dritter Strich, grün, mit eigenem `id`, der zwischen den beiden Stücken kommt, liegt über der Gruppe, auch über ihrem zweiten Stück, das in der Sammlung nach ihm kommt.

```pycon
>>> drei = '''(defrecord Spur (id Int) (curve (Curve Vec2)) (width Float) (color Color))
... (let [a (vec2 -3.0 0.0) b (vec2 0.0 0.0) c (vec2 3.0 0.0) d (vec2 2.0 0.0)]
...   (draw-strokes [(Spur :id 1 :curve (curve [a a b b]) :width 1.0 :color (rgb 1.0 0.0 0.0))
...                  (Spur :id 2 :curve (curve [d d c c]) :width 1.0 :color (rgb 0.0 1.0 0.0))
...                  (Spur :id 1 :curve (curve [b b c c]) :width 1.0 :color (rgb 0.0 0.0 1.0))]))'''
>>> picture(drei, 8, 2, 'g')
'8x2[0.0;0.0;0.0;0.0;0.0;0.1875;0.5;0.1875|0.0;0.0;0.0;0.0;0.0;0.1875;0.5;0.1875]'
```

## Modell

```python
def by_id(strokes, options, run, node):
    """The strokes in their order, those with the same id together at the place of the first; without id each alone."""
    groups = []
    for s in strokes:
        i = stroke_field(s, 'id', options, run, node)
        same = [g for g in groups if i is not None and g[0] == i]
        if same:
            same[0][1].append(s)
        else:
            groups.append((i, [s]))
    return [members for _, members in groups]
```
