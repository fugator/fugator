---
type: rule
id: DEVICE-69
title: "Vor dem ersten Bild ist es schwarz"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`on_screen` in [[DEVICE-68]]"
---
# DEVICE-69 Vor dem ersten Bild ist es schwarz

> Ein Bild-Ausgang ist vor dem ersten Bild schwarz.

Satz N69 zu P15, 6.3 ([[ADR-0124]]). Ein `NdiOut` schickt dann ein durchsichtiges ([[NDI-16]]).

```pycon
>>> islands = run_until('1', 1)
>>> stands(islands, 'main', 0), on_screen(stands(islands, 'main', 0))
(None, (0.0, 0.0, 0.0))
```
