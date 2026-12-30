---
type: rule
id: MODEL-44
title: "Eine Größe je Achse in `bind`"
status: decided
decisions:
  - "[[ADR-0200]]"
implementation: "`in_the_middle` in [[MODEL-19]]"
---
# MODEL-44 Eine Größe je Achse in `bind`

> Kommt eine Ecke in der Datei mit einer Größe je Achse in den Raum eines Gelenks, ist `scale` in `bind` die dritte Wurzel aus dem Betrag des Produkts der drei Größen.

Satz N44 ([[ADR-0200]]). Eine `Pose` hat eine Größe für alle Achsen ([[POSE-05]]). Meist ist sie auf allen gleich, etwa 0.01, wo eine Haut in Zentimetern an Gelenken in Metern hängt:

```pycon
>>> in_the_middle((2.0, 1.0, -4.0)), in_the_middle((0.5, 0.5, 0.5))
(2.0, 0.5)
```
