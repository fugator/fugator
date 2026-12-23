---
type: rule
id: FILE-59
title: "Anführungszeichen"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-59 Anführungszeichen

> Was in doppelten Anführungszeichen steht, ist eine Zelle, auch mit Trennzeichen und Zeilenwechseln darin, und `""` ist darin ein Anführungszeichen.

Satz N59 zu P13 ([[ADR-0133]]). Zu P13.

```pycon
>>> termin = '(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))'
>>> print(read_file('termine.csv', 'um;was\n18:00;"Führung; mit ""Anna"""', '(List Termin)', termin))
[(Termin :um 18:00:00 :was "Führung; mit \"Anna\"" :ort (None))]
>>> table_of('a,"b\nc,d"\r\n"","",e\r1,2', ',')
[(1, ['a', 'b\nc,d']), (3, ['', '', 'e']), (4, ['1', '2'])]
```

So beginnt nur eine ganze Zelle; mitten in einer ist ein Anführungszeichen ein Zeichen wie jedes andere:

```pycon
>>> table_of('5" Rohr;a "b" c', ';')
[(1, ['5" Rohr', 'a "b" c'])]
```

Steht hinter dem schließenden noch etwas oder fehlt es, lässt sich die Datei nicht lesen:

```pycon
>>> read_file('termine.csv', 'um;was\n18:00;"Führung" heute', '(List Termin)', '(defrecord Termin (um TimeOfDay) (was String))')
'termine.csv, Zeile 2: hinter einer Zelle in Anführungszeichen steht noch etwas'
>>> read_file('termine.csv', 'um;was\n18:00;"Führung\n20:00;Lesung', '(List Termin)', '(defrecord Termin (um TimeOfDay) (was String))')
'termine.csv, Zeile 2: ein Anführungszeichen hat kein Ende'
```

## Modell

```python
def table_of(text, separator):
    """The rows of a table, each the line in which it begins and its cells; not a line without a character (FILE-58)."""
    rows, i = [], 0
    while i < len(text):
        start, cells = i, []
        while not cells or text[i:i + 1] == separator:
            cell, i = cell_at(text, i + bool(cells), separator)
            cells.append(cell)
        if i > start:
            rows.append((line_at(text, start), cells))
        i += 2 if text[i:i + 2] == '\r\n' else 1
    return rows


def cell_at(text, i, separator):
    """(the cell that begins here, the place behind it)."""
    ends, cell, line = ('', separator, '\n', '\r'), '', line_at(text, i)
    if text[i:i + 1] != '"':
        while text[i:i + 1] not in ends:
            cell, i = cell + text[i], i + 1
        return cell, i
    while text[i:i + 1] == '"':                           # a second quote right behind the first stands for one
        end = text.find('"', i + 1)
        if end < 0:
            raise Unreadable(line, 'ein Anführungszeichen hat kein Ende')
        cell, i = cell + '"' * bool(cell or text[i - 1:i] == '"') + text[i + 1:end], end + 1
    if text[i:i + 1] not in ends:
        raise Unreadable(line, 'hinter einer Zelle in Anführungszeichen steht noch etwas')
    return cell, i
```
