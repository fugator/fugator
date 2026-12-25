---
type: rule
id: FILE-80
title: "Was nicht in eine Zelle geht"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-DATEI-01
---
# FILE-80 Was nicht in eine Zelle geht

> Ein Feld von `R`, dessen Typ nicht in einer Zelle stehen kann, ist `E-DATEI-01`.

Satz N80 zu P16 ([[ADR-0133]]). 

```fuga finding=E-DATEI-01@2
(defrecord Ort (pos Vec2))
(CsvLog log :file "orte.csv" :type Ort)
(ok? log)
```

```fuga clean value=true
(defenum Art (Kind) (Erwachsen))
(defrecord Gast (art Art) (am Date) (um (Option TimeOfDay)))
(CsvLog log :file "gast.csv" :type Gast)
(ok? log)
```

Ein Typ, der kein Record ist, hat keine Felder, und ein `Result` wird gelesen, nicht geschrieben:

```fuga finding=E-DATEI-01@1
(CsvLog log :file "zahl.csv" :type Int)
(ok? log)
```

```pycon
>>> found = defined(read('(defrecord Gast (alter Int)) (defrecord Falsch (alter (Result Int))) (defrecord Offen (alter Irgendwas))'))
>>> [fits_a_log(read(typ)[0], found) for typ in ('Gast', 'Falsch', 'Offen', 'Int', '(List Gast)', 'Irgendwas')]
[True, False, None, False, False, None]
```

```fuga clean open=library
(CsvLog log :file "gast.csv" :type Gast)
(ok? log)
```

```fuga finding=E-DATEI-01@2
(defrecord Gast (alter Int))
(CsvLog log :file "gast.csv" :type (List Gast))
(ok? log)
```

## Modell

```python
def fits_a_log(typ, found):
    """May a CsvLog take values of this type? None where no one knows a name in it."""
    if text_of(typ) not in found.records:
        return None if in_a_file(typ, found) is None else False
    return every_of(in_a_file(f[1], found, True) and not is_form(f[1], 'Result') for f in found.records[text_of(typ)][1])


@rule('FILE-80')
def type_of_a_line(facts):
    for tree in declared(facts, 'CsvLog'):
        typ = option(read_parts(tree, 1)[1], ':type')
        if typ is not None and fits_a_log(typ, defined_in(facts)) is False and not with_hole(typ):
            yield Finding('E-DATEI-01', tree.line, f'eine Zeile eines CsvLog ist ein Record, dessen Felder in Zellen stehen, kein {text_of(typ)}')
```
