---
type: rule
id: MODEL-15
title: "Die Namen aus der Datei"
status: decided
decisions:
  - "[[ADR-0200]]"
implementation: "`joints_of` in [[MODEL-13]]"
---
# MODEL-15 Die Namen aus der Datei

> `name` an einem `Joint` und an einer `Motion` ist der Name in der Datei, auch wenn er mehrmals vorkommt, und ohne einen der leere Text.

Satz N15 ([[ADR-0200]]). Der Host macht Namen nicht eindeutig und rät keinen, auch nicht den einer Bewegung:

```pycon
>>> [name for name, parent in joints_of([Knot('arm', (Knot('Bone'), Knot('Bone'), Knot()))])]
['arm', 'Bone', 'Bone', '']
```
