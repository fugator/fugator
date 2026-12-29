---
type: rule
id: MODEL-34
title: "y zeigt nach oben"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-34 y zeigt nach oben

> Im Raum des Modells zeigt y nach oben, und seine Achsen sind rechtshändig.

Satz N34 ([[ADR-0200]]). Wie in der Welt des Zeichnens ([[CAM-01]], [[CAM-08]]). Blender und manche FBX-Datei zeichnen mit z nach oben, und der Host dreht sie. Der Scheitel eines Menschen, dort bei (0, 0, 1.8), und seine Nase, dort bei (0, −0.1, 1.7):

```pycon
>>> standing((0.0, 0.0, 1.8), 'z'), standing((0.0, -0.1, 1.7), 'z'), standing((0.0, 1.8, 0.1), 'y')
((0.0, 1.8, -0.0), (0.0, 1.7, 0.1), (0.0, 1.8, 0.1))
```

## Modell

```python
def standing(p, up):
    """A point of the file, whose axis up points upwards, in the space of the model."""
    x, y, z = p
    return (x, z, -y) if up == 'z' else p
```
