---
type: rule
id: MODEL-35
title: "z zeigt nach vorn"
status: decided
decisions:
  - "[[ADR-0200]]"
implementation: "`standing` in [[MODEL-34]]"
---
# MODEL-35 z zeigt nach vorn

> Nennt die Datei eine Richtung nach vorn, ist es z.

Satz N35 ([[ADR-0200]]). Die Kamera ohne Angabe steht auf der Seite, zu der z zeigt ([[CAM-08]]), und sieht der Figur also ins Gesicht. Zwei Dateien mit z nach oben, eine nennt −y als vorn und eine +y:

```pycon
>>> standing((0.0, -1.0, 0.0), (0.0, 0.0, 1.0), (0.0, -1.0, 0.0)), standing((1.0, 1.0, 0.0), (0.0, 0.0, 1.0), (0.0, 1.0, 0.0))
((0.0, 0.0, 1.0), (-1.0, 0.0, 1.0))
```

Eine Datei in glTF nennt immer z.
