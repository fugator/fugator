---
type: rule
id: MODEL-28
title: "`bind`"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-28 `bind`

> `bind` hat eine `Pose` je Gelenk in der Folge von `joints`; sie bringt eine Ecke des Teils in den Raum dieses Gelenks und ist `(pose)`, wo die Datei keine nennt.

Satz N28 ([[ADR-0200]]). Jede Haut darf in der Datei anders zu den Gelenken liegen, darum steht es am Teil. Ein Kleid hängt an den Gelenken 0 und 2 von dreien:

```pycon
>>> binds_of(3, {0: 'b0', 2: 'b2'}, '(pose)')
['b0', '(pose)', 'b2']
```

## Modell

```python
def binds_of(joints, named, none):
    """The list bind of a part; named: place of a joint -> what the file says of it, none: a pose that changes nothing."""
    return [named.get(k, none) for k in range(joints)]
```
