---
type: rule
id: MODEL-34
title: "y zeigt nach oben"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-34 y zeigt nach oben

> Im Raum des Modells zeigt y nach oben, und seine Achsen sind rechtshändig; aus einem linkshändigen Raum kommt die Figur an, wie sie dort steht, und nicht als ihr Spiegelbild.

Satz N34 ([[ADR-0200]]). Wie in der Welt des Zeichnens ([[CAM-01]], [[CAM-08]]). `standing` bekommt einen Punkt der Datei und die Richtungen, die sie als oben und als vorn nennt. Blender und manche FBX-Datei zeichnen mit z nach oben, und der Host dreht sie. Der Scheitel eines Menschen, dort bei (0, 0, 1.75), und seine Nase, dort bei (0, −0.125, 1.625); dann eine Datei mit x nach oben und eine, die schon richtig steht:

```pycon
>>> x, y, z, back = (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (0.0, -1.0, 0.0)
>>> standing((0.0, 0.0, 1.75), z, back), standing((0.0, -0.125, 1.625), z, back)
((0.0, 1.75, 0.0), (0.0, 1.625, 0.125))
>>> standing((1.75, 0.25, 0.125), x, z), standing((0.5, 1.75, 0.125), y, z)
((-0.25, 1.75, 0.125), (0.5, 1.75, 0.125))
```

Ein linkshändiger Raum mit y nach oben, in dem die Figur nach −z schaut. Ihre rechte Hand bleibt die rechte:

```pycon
>>> [standing(p, (0.0, 1.0, 0.0), (0.0, 0.0, -1.0), left_handed=True) for p in ((-1.0, 0.0, 0.0), (0.0, 0.0, -1.0))]
[(-1.0, 0.0, 0.0), (0.0, 0.0, 1.0)]
```

## Modell

```python
def standing(p, up, front, left_handed=False):
    """A point of the file in the space of the model; up, front: the axes of the file that point upwards and to the front."""
    right = v_cross(front, up) if left_handed else v_cross(up, front)
    return tuple(v_dot(p, axis) for axis in (right, up, front))
```
