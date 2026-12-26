---
type: rule
id: LETTER-36
title: "Was ein Text deckt"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-36 Was ein Text deckt

> Ein Text deckt einen Probepunkt, wenn der Strahl der Kamera durch ihn die Ebene des Textes zwischen `near` und `far` in einem Punkt trifft, der im Umriss eines seiner Zeichen liegt.

Satz N36 zu Karte K1 ([[ADR-0161]]). Je vier der sechzehn Probepunkte der mittleren Texel ([[DRAW-40]]):

```pycon
>>> picture('(text "a" :size 1.0)', 4, 2)
'4x2[0.0;0.25;0.25;0.0|0.0;0.25;0.25;0.0]'
```

Was vor `near` oder hinter `far` liegt, deckt nichts, und eine Ebene, in der die Kamera steht, trifft kein Strahl in einem Punkt:

```pycon
>>> nah = ':camera (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 14.25003 :near {} :far {})'
>>> [picture('(text "a" :size 2.0 ' + nah.format(near, far) + ')', 4, 2) for near, far in ((8.5, 9.0), (1.0, 7.5), (7.5, 8.5))]
['4x2[0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0]', '4x2[0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0]', '4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]']
>>> picture('(text "a" :size 2.0 :pose (pose :rot (turn (vec3 0.0 1.0 0.0) (* 0.5 pi))))', 4, 2)
'4x2[0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0]'
```

## Modell

```python
WHITE = Color((1.0, 1.0, 1.0, 1.0))


def text_part(x, options, view, canvas, run, node):
    """The text of an element: what it covers, its depth and its colour."""
    placed = place_of(read_of(x, 'at', options, run, node, Vector((0.0, 0.0))), read_of(x, 'pose', options, run, node))
    color = read_of(x, 'color', options, run, node, WHITE)
    boxes = [box for sign, *box in read_of(x, 'text', options, run, node).signs]
    return boxes_part(boxes, placed, faded(color, options.get(':opacity', 1.0)), view, canvas)


def boxes_part(boxes, placed, color, view, canvas):
    """The boxes of the signs of one text, each (left, bottom, right, top) in its plane: a probe that any of them covers
    mixes once (LETTER-38)."""
    corners = [placed(0.0, 0.0), placed(1.0, 0.0), placed(0.0, 1.0)]
    normal = v_cross(*(v_sub(q, corners[0]) for q in corners[1:]))
    outlines = [oriented([project(view, q, canvas.aspect)[:2] for q in cut(view, [placed(a, b), placed(c, b), placed(c, d), placed(a, d)])])
                for a, b, c, d in boxes]
    return Part(lambda x, y, e: any(inside_polygon(outline, x, y) for outline in outlines),
                lambda e: plane_depth(view, corners, normal, e), lambda col, row: color)
```
