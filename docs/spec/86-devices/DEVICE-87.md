---
type: rule
id: DEVICE-87
title: "Der rohe Wert"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`levels_of` in [[DEVICE-85]]"
---
# DEVICE-87 Der rohe Wert

> Ein Element vom Typ `Int` setzt seinen Kanal auf den Wert, auf 0 bis 255 begrenzt.

Satz N87 zu P13 ([[ADR-0124]]).

```pycon
>>> [levels_of(n) for n in (0, 200, 255, 300, -1)]
[[0], [200], [255], [255], [0]]
```
