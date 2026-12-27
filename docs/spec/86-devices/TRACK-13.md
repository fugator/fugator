---
type: rule
id: TRACK-13
title: "Ein Sensor, der senkrecht nach oben schaut"
status: proposed
decisions:
  - "[[ADR-0178]]"
implementation: "`ahead_of` in [[TRACK-12]]"
---
# TRACK-13 Ein Sensor, der senkrecht nach oben schaut

> Schaut er so nach oben, gilt dasselbe mit dem unteren Rand seines Bilds.

Satz N2 ([[ADR-0178]]), für einen Sensor auf dem Boden. Auch das ist dasselbe wie beim Kippen: Schaut ein Sensor an der Wand immer steiler nach oben, liegt am unteren Rand, was vor ihm war. Eine Hand 2 m über ihm, im Bild auf der Seite des unteren Rands und rechts der Mitte:

```pycon
>>> str(in_the_room((500, 1000, 2000), up=(0, 0, 1)))
'(-0.5 2.0 1.0)'
```
