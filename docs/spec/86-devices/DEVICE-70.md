---
type: rule
id: DEVICE-70
title: "Durchsichtig ist auf der Wand schwarz"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`on_screen` in [[DEVICE-68]]"
---
# DEVICE-70 Durchsichtig ist auf der Wand schwarz

> Wo ein Bild durchsichtig ist, zeigt der Ausgang schwarz.

Satz N70 zu P15 ([[ADR-0124]]). Ein Beamer hat nichts dahinter; bei einem `NdiOut` ist es anders ([[NDI-13]]). Halb durchsichtiges Rot ist halb so hell:

```pycon
>>> on_screen(Color((0.0, 0.0, 0.0, 0.0))), on_screen(Color((0.5, 0.0, 0.0, 0.5)))
((0.0, 0.0, 0.0), (0.5, 0.0, 0.0))
```
