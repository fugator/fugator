---
type: rule
id: LETTER-24
title: "Die Schrift sagt, wie es aussieht"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-24 Die Schrift sagt, wie es aussieht

> Welche Bilder für einen Text stehen, wie breit sie sind und wie sie sich verbinden, sagt die Schrift.

Satz N24 zu P6 ([[ADR-0161]]). Das Modell öffnet keine Schriftdatei und rechnet jede mit den Maßen einer Probeschrift (T1): Jedes Zeichen ist ein gefülltes Quadrat, so hoch und breit wie `:size`, 0.8 davon über der Linie, auf der die Buchstaben stehen, 0.2 darunter; Leerraum ist genauso breit und leer. Eine Schrift, die `fi` zu einem Bild verbindet, gäbe hier dessen Breite:

```pycon
>>> first_value('(extent (layout "fi" :size 1.0))')
'(2.0 1.0)'
```

Ein Zeichen ist, was man als eines sieht, hier ein `e` mit einem Akzent als eigenem Codepunkt und eine Familie aus drei Emoji ([[TEXT-29]]):

```pycon
>>> len(set_text('e\u0301', {}, None).signs), len(set_text('👩‍👩‍👧', {}, None).signs)
(1, 1)
```

## Modell

```python
def advance(sign, size, digits):
    """How far the place behind a sign lies from the one before it, exactly, in the test font."""
    return whole(size) // (2 if digits == ':natural' and sign[0] == '1' else 1)
```
