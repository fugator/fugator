---
type: rule
id: MODEL-11
title: "`Part` und `Corner`"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-11 `Part` und `Corner`

> Die Bibliothek hat den Record `Part` mit den Feldern `mesh` vom Typ `(Mesh Corner)`, `bind` vom Typ `(List Pose)`, `color` vom Typ `Color` und `image` vom Typ `Int`, und den Record `Corner` mit den Feldern `pos` und `normal` vom Typ `Vec3`, `uv` vom Typ `Vec2`, `j0`, `j1`, `j2` und `j3` vom Typ `Int` und `w0`, `w1`, `w2` und `w3` vom Typ `Float`.

Satz N11 ([[ADR-0200]]). Ein `Corner` hat ein `pos` und ist damit ein Eckpunkt ([[DRAW-17]]); ein Teil zeichnet sich mit `draw`:

```fuga clean value=gpu[1.0] size=2x2
(let [e (fn [x y] (Corner :pos (vec3 x y 0.0) :normal (vec3 0.0 0.0 1.0) :uv (vec2 0.0 0.0) :j0 0 :j1 0 :j2 0 :j3 0 :w0 1.0 :w1 0.0 :w2 0.0 :w3 0.0))
      t (Part :mesh (mesh [(e -9.0 -9.0) (e 9.0 -9.0) (e 0.0 9.0)]) :bind [(pose)] :color (rgb 1.0 0.0 0.0) :image -1)
      r (draw t.mesh :fragment (fn [f _] t.color))
      c (texel r (ivec2 0 1))]
  c.r)
```

```fuga finding=E-TYP-09@1
(let [t (Part :mesh (mesh (list Vec3)) :bind (list Pose) :color (rgb 1.0 0.0 0.0) :image -1)] t.image)
```

```fuga finding=E-TYP-11@1
(defop gewicht [(e Corner)] -> Float e.weight)
1
```

## Modell

```python
library_record('Part', {'mesh': Con('Mesh', (Con('Corner'),)), 'bind': list_type(POSE), 'color': COLOR, 'image': INT})
library_record('Corner', {'pos': VEC3, 'normal': VEC3, 'uv': VEC2, **{f'j{k}': INT for k in range(4)}, **{f'w{k}': FLOAT for k in range(4)}})
```
