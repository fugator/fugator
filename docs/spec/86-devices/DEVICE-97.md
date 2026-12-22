---
type: rule
id: DEVICE-97
title: "Ein Bild mit einer Zahl, die nicht endlich ist"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`on_screen` in [[DEVICE-68]]"
---
# DEVICE-97 Ein Bild mit einer Zahl, die nicht endlich ist

> Am Bildausgang wird, was nicht endlich ist, Schwarz.

Satz N97 zu 6.5 Punkt 6 ([[ADR-0124]]).

```pycon
>>> on_screen(math.nan), on_screen(Color((math.inf, 0.5, 0.5, 1.0))), on_screen(Color((0.5, 0.5, 0.5, math.nan)))
((0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0))
```
