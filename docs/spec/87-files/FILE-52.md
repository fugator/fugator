---
type: rule
id: FILE-52
title: "Die erste Zeile"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-52 Die erste Zeile

> Ihre erste Zeile nennt die Felder.

Satz N52 zu P13 ([[ADR-0133]]). Zu P13. In welcher Folge die Spalten stehen, ist gleich:

```pycon
>>> termin = '(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))'
>>> read_file('termine.csv', 'Um;Was\n18:00;Führung', '(List Termin)', termin)
'[(Termin :um 18:00:00 :was "Führung" :ort (None))]'
>>> read_file('termine.csv', 'was;ort;um\nFührung;Hof;18:00\nLesung;Saal;20:00', '(List Termin)', termin)
'[(Termin :um 18:00:00 :was "Führung" :ort (Some "Hof"))|(Termin :um 20:00:00 :was "Lesung" :ort (Some "Saal"))]'
```

Steht nur sie da, ist die Liste leer:

```pycon
>>> read_file('termine.csv', 'um;was', '(List Termin)', '(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))')
'[]'
```

## Modell

```python
def rows_of(file, text, typ, trees):
    """The list a table gives: from each row behind the first an object with the names of the first."""
    r = Reading(file, trees, separator_of(text))
    (line, names), *rows = table_of(text, r.separator) or [(1, [])]
    fits_the_head(names, line, typ, r)
    return Items(value_of(typ, row_part(names, cells, line), r) for line, cells in rows)
```
