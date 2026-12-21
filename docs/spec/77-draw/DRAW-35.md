---
type: rule
id: DRAW-35
title: "Felder linear über das Dreieck"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-35 Felder linear über das Dreieck

> In `f` sind die Felder des Eckpunkts aus `Float`, Vektoren und `Color` linear über das Dreieck in der Welt gemischt, dort, wo dieser Strahl die Ebene des Dreiecks trifft.

Satz N25b ([[ADR-0094]], P5). Linear in der Welt ist, was GPUs „perspektivisch richtig“ nennen. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 2 und 3. Jeder Eckpunkt hat das Gewicht des Teils des Dreiecks, der ihm gegenüber liegt; im Texel oben links trifft der Strahl die Ebene bei (−0.5, 0.5), und dort ist `hell`, 1.0 nur an der Ecke (1, 1), ein Viertel:

```pycon
>>> picture('''(defrecord Ecke (pos Vec2) (hell Float))
... (draw (mesh [(Ecke :pos (vec2 -1.0 1.0) :hell 0.0) (Ecke :pos (vec2 1.0 1.0) :hell 1.0) (Ecke :pos (vec2 -1.0 -1.0) :hell 0.0)])
...   :fragment (fn [f i] (rgb f.hell f.hell f.hell)))''', 2, 2, 'r')
'2x2[0.25;0.28125|0.09375;0.0]'
```

Schräg zur Kamera, die Ecke (1, 1) bei z = −8, doppelt so weit weg: Das Dreieck sieht aus wie vorher, aber auf dem Bild halb so weit ist in der Welt näher an der fernen Ecke; `hell` ist dort kleiner als auf dem Bild linear:

```pycon
>>> picture('''(defrecord Ecke (pos Vec3) (hell Float))
... (draw (mesh [(Ecke :pos (vec3 -1.0 1.0 0.0) :hell 0.0) (Ecke :pos (vec3 1.0 1.0 0.0) :hell 1.0) (Ecke :pos (vec3 -1.0 -1.0 0.0) :hell 0.0)])
...   :fragment (fn [f i] (rgb f.hell f.hell f.hell)))''', 4, 4, 'r')
'4x4[0.125;0.375;0.625;0.328125|0.125;0.375;0.234375;0.0|0.125;0.140625;0.0;0.0|0.046875;0.0;0.0;0.0]'
>>> picture('''(defrecord Ecke (pos Vec3) (hell Float))
... (draw (mesh [(Ecke :pos (vec3 -1.0 1.0 0.0) :hell 0.0) (Ecke :pos (vec3 2.0 2.0 -8.0) :hell 1.0) (Ecke :pos (vec3 -1.0 -1.0 0.0) :hell 0.0)])
...   :fragment (fn [f i] (rgb f.hell f.hell f.hell)))''', 4, 4, 'r')
'4x4[0.066650390625;0.230712890625;0.45458984375;0.291748046875|0.066650390625;0.230712890625;0.17041015625;0.0|0.066650390625;0.0865478515625;0.0;0.0|0.024993896484375;0.0;0.0;0.0]'
```

## Modell

```python
def plane_depth(view, corners, normal, e):
    """The depth t at which the ray eye + t·e meets the plane of the triangle (CAM-06: a point of the ray has the depth t)."""
    return f_div(v_dot(normal, v_sub(corners[0], view.eye)), v_dot(normal, e))


def mixed_vertex(vertices, corners, normal, view, e):
    """f: the vertex, its Float, vector and Color fields mixed where the ray meets the plane, each corner with the
    share of the triangle opposite it; the other fields from the first vertex (DRAW-36)."""
    h = v_add(view.eye, v_mul(e, plane_depth(view, corners, normal, e)))
    nn = v_dot(normal, normal)
    a, b, c = corners
    ws = [f_div(v_dot(normal, v_cross(v_sub(q, h), v_sub(r, h))), nn) for q, r in ((b, c), (c, a), (a, b))]
    if isinstance(vertices[0], Record):
        return Record(vertices[0].name, tuple((name, weighted(ws, [dict(v.fields)[name] for v in vertices]) if along(value) else value)
                                              for name, value in vertices[0].fields))
    return weighted(ws, list(vertices))
```
