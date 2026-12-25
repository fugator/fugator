---
type: rule
id: FILE-37
title: "Was der Host bereithält"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-37 Was der Host bereithält

> Der Host hält von einem `Images` die gelesenen Bilder und ihre beiden Nachbarn geladen.

Satz N37 zu P10 ([[ADR-0133]]). In der Diashow ist damit jedes Foto da, wenn die Überblendung beginnt. `kept_ready` bekommt, welche Plätze ein Tick liest, und die Zahl der Bilder:

```pycon
>>> kept_ready([2, 3], 12), kept_ready([0], 12), kept_ready([0], 2), kept_ready([], 12)
([1, 2, 3, 4], [0, 1, 11], [0, 1], [])
```

Ein Bild, das der Host nicht bereithält und das ein Tick liest, lädt er dann; bis dahin gilt [[FILE-24]]. Im Modell ist jedes Bild sofort da, wenn das Drehbuch nichts anderes sagt ([[MEDIA-05]]).

## Modell

```python
def kept_ready(read_, count):
    """The places of a folder of so many pictures that the host keeps loaded while a tick reads these."""
    return sorted({near % count for place in read_ for near in (place - 1, place, place + 1)})
```
