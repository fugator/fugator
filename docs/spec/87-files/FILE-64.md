---
type: rule
id: FILE-64
title: "Eine Datei, die sich ständig ändert"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`taken` in [[FILE-63]]"
---
# FILE-64 Eine Datei, die sich ständig ändert

> Ändert sie sich länger als zwei Sekunden ohne eine solche Pause, nimmt er jeden Inhalt, der sich lesen lässt.

Satz N64 zu P15 ([[ADR-0133]]). Zu P15. Ein Messgerät schreibt `wert.json` zehnmal in der Sekunde: Ab 2 s sieht das Programm jeden Wert.

```pycon
>>> taken(range(0, 2301, 100))
[(2000, 20), (2100, 21), (2200, 22), (2300, 23)]
```

Erwischt der Host dabei eine halb geschriebene, wartet er auf die nächste:

```pycon
>>> taken(range(0, 2301, 100), readable=[*range(0, 21), 22, 23])
[(2000, 20), (2200, 22), (2300, 23)]
```

Nach einer Pause von einer halben Sekunde beginnt die Zeit neu:

```pycon
>>> taken([*range(0, 2101, 100), 2600, 2700])
[(2000, 20), (2100, 21), (3200, 23)]
```
