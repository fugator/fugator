---
type: rule
id: FILE-56
title: "Eine erste Zeile, die nicht passt"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-56 Eine erste Zeile, die nicht passt

> Nennt die erste Zeile einer Tabelle zwei Spalten für ein Feld oder keine für eines, das weder `:else` hat noch eine `Option` ist, lässt sich die Datei nicht lesen.

Satz N56 zu P13 ([[ADR-0133]]). Zu P13. Ohne Kopfzeile ist die erste Zeile ein Termin, und keine Spalte heißt `um`:

```pycon
>>> termin = '(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))'
>>> read_file('termine.csv', '18:00;Führung', '(List Termin)', termin)
'termine.csv, Zeile 1: keine Spalte heißt um'
>>> read_file('termine.csv', '\num;was;Um\n18:00;Führung;19:00', '(List Termin)', termin)
'termine.csv, Zeile 2: zwei Spalten heißen um'
>>> read_file('termine.csv', '', '(List Termin)', termin)
'termine.csv, Zeile 1: keine Spalte heißt um'
```

Eine Spalte, die der Record nicht nennt, darf zweimal dastehen, und fehlen darf eine für ein Feld mit `:else` oder eine `Option`:

```pycon
>>> read_file('a.csv', 'x;x;n\n1;2;3', '(List A)', '(defrecord A (n Int) (m Int :else 4) (o (Option Int)))')
'[(A :n 3 :m 4 :o (None))]'
```

## Modell

```python
def fits_the_head(names, line, typ, r):
    """The names of the columns have one for each field that needs one, and no two for a field; else the file cannot be read."""
    record = typ.items[1] if is_form(typ, 'Result') else typ
    for f, of, options in r.found.records[text_of(record)][1]:
        found = [name for name in names if folded(name) == folded(f.text)]
        if len(found) > 1:
            raise Unreadable(line, f'zwei Spalten heißen {f.text}')
        if not found and ':else' not in options and not is_form(of, 'Option'):
            raise Unreadable(line, f'keine Spalte heißt {f.text}')
```
