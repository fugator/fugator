---
type: rule
id: MODEL-15
title: "Der Name eines Gelenks"
status: decided
decisions:
  - "[[ADR-0200]]"
implementation: "`joints_of` in [[MODEL-13]]"
---
# MODEL-15 Der Name eines Gelenks

> `name` ist der Name in der Datei, auch wenn er mehrmals vorkommt, und ohne einen der leere Text.

Satz N15 ([[ADR-0200]]). Der Host macht Namen nicht eindeutig und rät keinen:

```pycon
>>> [name for name, parent in joints_of([Knot('arm', (Knot('Bone'), Knot('Bone'), Knot()))])]
['arm', 'Bone', 'Bone', '']
```
