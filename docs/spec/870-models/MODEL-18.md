---
type: rule
id: MODEL-18
title: "Eine Größe je Achse, unter der nichts hängt"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-18 Eine Größe je Achse, unter der nichts hängt

> Hat ein Knoten ohne Unterknoten eine Größe, die negativ ist oder sich je Achse um mehr als ein Hunderttausendstel der größten unterscheidet, und ändert keine Bewegung sie, steckt sie in den Ecken seiner Teile ohne Haut und in jedem `bind` für ihn, und sein `scale` ist 1.

Satz N18 ([[ADR-0200]]). Ein Würfel, in Blender auf (2, 1, 1) gestreckt: Seine Ecke bei (1, 1, 1) kommt als (2, 1, 1) an. Ebenso ein Spiegelbild. Eine Größe, die auf allen Achsen gleich ist, bleibt am Gelenk, auch wenn die Datei sie auf einer Achse nur gerundet hat:

```pycon
>>> scaled((2.0, 1.0, 1.0), False, False), scaled((-1.0, 1.0, 1.0), False, False), scaled((2.0, 1.0, 2.0), False, False)
(((2.0, 1.0, 1.0), 1.0), ((-1.0, 1.0, 1.0), 1.0), ((2.0, 1.0, 2.0), 1.0))
>>> scaled((0.5, 0.5, 0.5), False, False), scaled((1.0, 1.0, 1.000001), False, False)
(((1.0, 1.0, 1.0), 0.5), ((1.0, 1.0, 1.0), 1.0000003576278687))
>>> scaled((1.0, 1.00002, 1.0), False, False), scaled((100000.0, 100000.0, 99999.0), False, False)[0]
(((1.0, 1.00002, 1.0), 1.0), (1.0, 1.0, 1.0))
```

Auch die Größe 0, mit der mancher einen Teil versteckt, ist auf allen Achsen gleich und nicht negativ:

```pycon
>>> scaled((0.0, 0.0, 0.0), False, False)
((1.0, 1.0, 1.0), 0.0)
```

Ein Teil mit Haut hört nur auf seine Gelenke, darum bleibt an seinen Ecken alles, wie es ist. Hängt eine Haut an einem so gestreckten Knoten, steht seine Größe in ihrem `bind` ([[MODEL-44]]).

## Modell

```python
def scaled(scales, below, moved):
    """(what stands in the corners of its parts per axis, the scale of the joint) for a node with these three scales; below: does a
    node hang below it; moved: does a motion change them."""
    even = max(scales) - min(scales) <= max(scales) / 100000
    return ((1.0, 1.0, 1.0), in_the_middle(scales)) if even or below or moved else (scales, 1.0)
```
