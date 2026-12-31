---
type: rule
id: MODEL-24
title: "Was eine Haltung ist"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-24 Was eine Haltung ist

> Eine Haltung ist eine Liste mit einer `Pose` je Gelenk in der Folge von `joints`, seiner Lage in seinem `parent`.

Satz N24 ([[ADR-0200]]). Damit ist jede Haltung für sich genug, um die Figur hinzustellen, und zwei Haltungen lassen sich Gelenk für Gelenk mischen. Kommen sie aus verschiedenen Bewegungen, vergleicht das Programm vorher die Vorzeichen der Drehungen, denn [[MODEL-26]] richtet sie nur innerhalb einer Bewegung. Die Bewegung bewegt nur Gelenk 1 von dreien:

```pycon
>>> posture(['r0', 'r1', 'r2'], {1: 'gebeugt'})
['r0', 'gebeugt', 'r2']
```

## Modell

```python
def posture(rests, moved):
    """A pose of a motion: the pose of every joint in its parent; moved: place -> the pose of a joint that the motion moves."""
    return [moved.get(k, rest) for k, rest in enumerate(rests)]
```
