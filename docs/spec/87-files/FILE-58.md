---
type: rule
id: FILE-58
title: "Zu viele Zellen und keine"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-58 Zu viele Zellen und keine

> Eine Zeile mit mehr Zellen als die erste lässt sich nicht lesen; eine Zeile ohne ein Zeichen übergeht der Host.

Satz N58 zu P13 ([[ADR-0133]]). Zu P13.

```pycon
>>> termin = '(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))'
>>> read_file('termine.csv', 'um;was;ort\n18:00;Führung;Hof;2', '(List Termin)', termin)
'termine.csv, Zeile 2: eine Zeile mit 4 Zellen ist kein Termin'
>>> read_file('termine.csv', '\num;was\n18:00;Führung\n\n\r\n20:00;Lesung\n', '(List Termin)', termin)
'[(Termin :um 18:00:00 :was "Führung" :ort (None))|(Termin :um 20:00:00 :was "Lesung" :ort (None))]'
```

Eine Zeile, in der nur Trennzeichen oder Anführungszeichen stehen, hat Zeichen:

```pycon
>>> read_file('termine.csv', 'um;was\n;', '(List Termin)', '(defrecord Termin (um TimeOfDay) (was String))')
'termine.csv, Zeile 2: um fehlt'
>>> read_file('a.csv', 's\n""\n\nb', '(List A)', '(defrecord A (s String))')
'[(A :s "")|(A :s "b")]'
```

## Modell

```python
def row_part(names, cells, line):
    """A row as an object with the names of the first row; cells missing at its end are empty (FILE-57)."""
    if len(cells) > len(names):
        return Part('long row', len(cells), line)
    return Part('object', tuple((name, Part('cell', cell, line)) for name, cell in zip(names, cells + [''] * len(names))), line)
```
