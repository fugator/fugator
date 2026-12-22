---
type: rule
id: DEVICE-79
title: "Lauter als eins geht nicht"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`played` in [[DEVICE-77]]"
---
# DEVICE-79 Lauter als eins geht nicht

> Ein Sample unter −1.0 oder über 1.0 spielt ein Gerät der Art `AudioOut` als −1.0 oder 1.0.

Satz N79 zu P4 ([[ADR-0124]]). Begrenzt wird, was am Kanal ankommt; ein Mittel aus zwei Seiten wird erst gebildet.

```pycon
>>> played(1.5, 2), played(-3.0, 1), played((1.5, 0.0), 1)
([1.0, 1.0], [-1.0], [0.75])
```
