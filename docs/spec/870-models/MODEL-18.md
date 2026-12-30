---
type: rule
id: MODEL-18
title: "Eine Größe je Achse, unter der nichts hängt"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-18 Eine Größe je Achse, unter der nichts hängt

> Hat ein Knoten ohne Unterknoten eine Größe, die je Achse verschieden oder negativ ist und die keine Bewegung ändert, steckt sie in den Ecken seiner Teile, und sein `scale` ist 1.

Satz N18 ([[ADR-0200]]). Ein Würfel, in Blender auf (2, 1, 1) gestreckt: Seine Ecke bei (1, 1, 1) kommt als (2, 1, 1) an. Ebenso ein Spiegelbild. Eine Größe, die auf allen Achsen gleich ist, bleibt am Gelenk, so wie sie in der Datei steht:

```pycon
>>> scaled((2.0, 1.0, 1.0), False, False), scaled((-1.0, 1.0, 1.0), False, False), scaled((2.0, 1.0, 2.0), False, False)
(((2.0, 1.0, 1.0), 1.0), ((-1.0, 1.0, 1.0), 1.0), ((2.0, 1.0, 2.0), 1.0))
>>> scaled((0.3, 0.3, 0.3), False, False)
((1.0, 1.0, 1.0), 0.3)
```

Auch die Größe 0, mit der mancher einen Teil versteckt, ist auf allen Achsen gleich und nicht negativ:

```pycon
>>> scaled((0.0, 0.0, 0.0), False, False)
((1.0, 1.0, 1.0), 0.0)
```

## Modell

```python
def scaled(scales, below, moved):
    """(what stands in the corners of its parts per axis, the scale of the joint) for a node with these three scales; below: does a
    node hang below it; moved: does a motion change them."""
    even = scales[0] == scales[1] == scales[2] >= 0.0
    if not (even or below or moved):
        return scales, 1.0
    return (1.0, 1.0, 1.0), max(scales) if even else in_the_middle(scales)
```
