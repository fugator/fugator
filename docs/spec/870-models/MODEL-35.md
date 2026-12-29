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

Satz N35 ([[ADR-0200]]). Die Kamera ohne Angabe steht auf der Seite, zu der z zeigt ([[CAM-08]]), und sieht der Figur also ins Gesicht. Im zweiten Beispiel von [[MODEL-34]] nennt die Datei −y als vorn; die Nase steht danach bei z = 0.1:

```pycon
>>> standing((0.0, -1.0, 0.0), 'z')
(0.0, 0.0, 1.0)
```
