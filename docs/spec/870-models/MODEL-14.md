---
type: rule
id: MODEL-14
title: "Die Folge der Bewegungen, Bilder und Teile"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-14 Die Folge der Bewegungen, Bilder und Teile

> `motions`, `images` und die Teile eines Knotens stehen in der Folge der Datei, und Teile verschiedener Knoten in der Folge der Knoten.

Satz N14 ([[ADR-0200]]). `(at m.motions 0)` ist also die Bewegung, die in Blender zuoberst steht. Der Hut hängt am Kopf, der Kopf an der Figur:

```pycon
>>> parts_in_order([Knot('figur', (Knot('kopf', (Knot('hut', (), ('hut',)),), ('gesicht', 'haar')), Knot('fuss', (), ('schuh',))), ('rumpf',))])
['rumpf', 'gesicht', 'haar', 'hut', 'schuh']
```

## Modell

```python
def parts_in_order(knots):
    return [part for knot in knots for part in (*knot.parts, *parts_in_order(knot.below))]
```
