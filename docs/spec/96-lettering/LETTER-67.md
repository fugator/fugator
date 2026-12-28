---
type: rule
id: LETTER-67
title: "Eine Schriftdatei, die halb gespeichert ist"
status: decided
decisions:
  - "[[ADR-0183]]"
---
# LETTER-67 Eine Schriftdatei, die halb gespeichert ist

> Lässt sich eine neue Fassung einer Schriftdatei nicht lesen, gilt die Schrift weiter, die davor galt.

Zu #1008, Punkt 1 ([[ADR-0183]]), wie bei einem Bild oder Film ([[FILE-24]]): „ein fehlgeschlagenes Neuladen behält das Alte“ (E18 Regel 9). Jemand arbeitet an `titel.ttf`, und der Rechner liest die Datei, während sie erst halb gespeichert ist. Der Titel an der Wand springt dann nicht in eine andere Schrift und zurück. [[LETTER-03]] sagt, was gilt, solange noch nie eine Schrift zu lesen war, und wenn die Datei fehlt.

`font_that_holds` bekommt, was der Host nacheinander in der Datei fand: eine Schrift, `None`, wo keine Datei war, und `UNREADABLE`, wo sich der Inhalt nicht als Schrift lesen ließ. War die Datei dazwischen weg, galt davor die mitgebrachte Schrift, und die gilt dann weiter:

```pycon
>>> font_that_holds(['alt', UNREADABLE]), font_that_holds(['alt', UNREADABLE, 'neu'])
('alt', 'neu')
>>> font_that_holds([]), font_that_holds([UNREADABLE]), font_that_holds(['alt', None]), font_that_holds(['alt', None, UNREADABLE])
('brought along', 'brought along', 'brought along', 'brought along')
```

## Modell

```python
def font_that_holds(found):
    """The font a text is set with, by what the host found in its file one after the other."""
    return next((font or 'brought along' for font in reversed(found) if font != UNREADABLE), 'brought along')
```
