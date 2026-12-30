---
type: rule
id: MODEL-27
title: "Was ein Teil ist"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-27 Was ein Teil ist

> Ein Teil sind die Dreiecke des Netzes an einem Knoten, die dasselbe Material haben, in der Folge der Datei, und die Teile eines Netzes stehen in der Folge ihrer ersten Dreiecke.

Satz N27 ([[ADR-0200]]). Haut und Kleid sind also zwei Teile, wenn sie zwei Materialien haben, und ein Netz an zwei Knoten steht zweimal da. Ein Netz aus fünf Dreiecken:

```pycon
>>> parts_of(['haut', 'kleid', 'haut', 'haut', 'kleid']), parts_of([])
([('haut', [0, 2, 3]), ('kleid', [1, 4])], [])
```

Zuerst steht der Teil, zu dem das erste Dreieck gehört, gleich in welcher Folge die Datei ihre Materialien nennt.

## Modell

```python
def parts_of(materials):
    """The parts of a mesh at a node: (material, places of its triangles), materials: the one of each triangle, in the order of the file."""
    return [(m, [k for k, other in enumerate(materials) if other == m]) for m in dict.fromkeys(materials)]
```
