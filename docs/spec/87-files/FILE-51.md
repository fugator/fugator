---
type: rule
id: FILE-51
title: "Was aus einer Tabelle kommt"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-DATEI-01
---
# FILE-51 Was aus einer Tabelle kommt

> Aus einer Tabelle kommt eine Liste von Records oder von `Result` davon, je Zeile einer, mit Feldern, die in einer Zelle stehen können; ein anderer Typ ist `E-DATEI-01`.

Satz N51 zu P13 ([[ADR-0133]]). 

```fuga finding=E-DATEI-01@1
(File a :file "a.csv" :type (List Int) :else (list Int) :watch true)
(file a)
```

```fuga finding=E-DATEI-01@2
(defrecord Ort (pos Vec2))
(File a :file "a.csv" :type (List Ort) :else (list Ort) :watch true)
(count (file a))
```

```fuga finding=E-DATEI-01@2
(defrecord Ort (name String))
(File a :file "a.csv" :type Ort :else (Ort :name "") :watch true)
(ok? a)
```

Ein Feld kann eine `Option` sein, denn eine Zelle kann leer sein:

```fuga clean value=0
(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))
(File termine :file "termine.csv" :type (List Termin) :else (list Termin) :watch true)
(count (file termine))
```

Aus JSON darf ein Record alles tragen, was [[FILE-48]] nennt:

```fuga clean value=0
(defrecord Ort (pos Vec2))
(File a :file "a.json" :type (List Ort) :else (list Ort) :watch true)
(count (file a))
```

```pycon
>>> found = defined(read('(defenum Modus (Ruhe)) (defrecord Gut (a String) (b (Option Date)) (c Modus) (d (Result Int))) (defrecord L (a (List Int))) (defrecord R (g Gut)) (defrecord M (m (Map String Int)))'))
>>> [from_a_table(read(typ)[0], found) for typ in ('(List Gut)', '(List (Result Gut))', '(List (Result Gut Error))', '(List L)', '(List R)', '(List M)', '(List (Option Gut))', '(List Modus)', '(Map String Gut)', 'Gut')]
[True, True, True, False, False, False, False, False, False, False]
>>> [from_a_table(read(typ)[0], defined(read('(defrecord U (a Irgendwas))'))) for typ in ('(List U)', '(List Irgendwas)')]
[None, None]
```

## Modell

```python
def from_a_table(typ, found):
    """Is this a list of records, or of Result of one, whose fields stand in cells? None where no one knows a name in it."""
    row = typ.items[1] if is_form(typ, 'List') and len(typ.items) == 2 else None
    if is_form(row, 'Result') and len(row.items) > 1:
        row = row.items[1]
    if row is None or text_of(row) not in found.records:
        return None if row is not None and in_a_file(row, found) is None else False
    return every_of(in_a_file(f[1], found, True) for f in found.records[text_of(row)][1])


@rule('FILE-51')
def type_of_a_table(facts):
    for tree, path, typ in file_types(facts):
        if text_of(typ) != 'String' and path.endswith('.csv') and from_a_table(typ, defined_in(facts)) is False:
            yield Finding('E-DATEI-01', tree.line, f'aus einer Tabelle kommt eine Liste von Records, deren Felder in Zellen stehen, kein {text_of(typ)}')
```
