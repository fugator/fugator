---
type: rule
id: LETTER-09
title: "Die Größe der Schrift"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-09 Die Größe der Schrift

> `:size` ist die Größe der Schrift, die Höhe des Felds, in das ihre Zeichen gezeichnet sind, in Einheiten der Welt; ohne Angabe ist sie 0.1.

Satz N9, die Antwort A auf Karte K2 ([[ADR-0161]]): „Wie Orte und Striche im Bild“. Das Bild ist 2 hoch ([[CAM-08]]); 0.5 ist also ein Viertel davon:

```pycon
>>> first_value('(extent (layout "abc" :size 0.5))')
'(1.5 0.5)'
```

Ohne Angabe sind es auf 1080 Zeilen 54 Pixel, etwa die Größe eines Untertitels:

```fuga clean value=true
(= (extent (layout "abc")) (extent (layout "abc" :size 0.1)))
```

## Modell

```python
def size_of_signs(options):
    return options.get(':size', single(0.1))
```
