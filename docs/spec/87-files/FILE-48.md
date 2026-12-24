---
type: rule
id: FILE-48
title: "Welche Typen eine Datei trägt"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-DATEI-01
---
# FILE-48 Welche Typen eine Datei trägt

> Der Typ hinter `:type` ist `String`, `Int`, `Float`, `Bool`, `WallTime`, `Date`, `TimeOfDay`, `Vec2`, `Vec3`, ein Enum ohne Payload oder ein Record, eine Liste, eine `Option`, ein `Result` oder eine `Map` mit `String` als Schlüssel aus solchen Typen; ein anderer ist `E-DATEI-01`.

Satz N48 zu P13 ([[ADR-0133]]). Ein Record steht dabei für seine Felder, auch wenn er sich in einer Liste selbst enthält:

```pycon
>>> program = '(defenum Modus (Ruhe) (Sturm)) (defenum Form (Kreis Float)) (defrecord Termin (um TimeOfDay) (teile (List Termin))) (defrecord Bild (farbe Color))'
>>> types = ('String', 'Int', 'Float', 'Bool', 'WallTime', 'Date', 'TimeOfDay', 'Vec2', 'Vec3', 'Modus', 'Termin', '(List Int)', '(Option Termin)', '(Result Int)', '(Result Int Error)', '(Map String (List Modus))')
>>> all(in_a_file(read(typ)[0], defined(read(program))) for typ in types)
True
>>> types = ('Color', 'Form', 'Bild', 'ShowTime', 'Duration', 'Unit', 'Audio', '(Texture Color)', '(List Color)', '(Option Form)', '(Map Int String)', '(Map String Bild)', '(Events Int)', '(Fn [Int] Int)', '[Int]', '(Result Int String)', '(Result Color Error)')
>>> [typ for typ in types if in_a_file(read(typ)[0], defined(read(program))) is not False]
[]
```

Von einem `Result` nennt man den Typ des Werts; der Fehler ist immer ein `Error` ([[FAIL-27]]), denn eine Datei kennt keine anderen Gründe:

```fuga finding=E-DATEI-01@2
(defenum Grund (KeinNetz) (KeinSensor))
(File a :file "a.json" :type (List (Result Int Grund)) :else (list (Result Int Grund)) :watch true)
(count (file a))
```

Einen Namen, den niemand kennt, meldet diese Regel nicht; er kann aus der Bibliothek kommen (Kasten `library` in [[20-expressions]]), und für eine falsche Zahl von Typen gibt es einen eigenen Befund ([[TYPE-14]]):

```pycon
>>> [in_a_file(read(typ)[0], defined(())) for typ in ('Irgendwas', '(List Irgendwas)', '(Irgendwas Int)', '(List)', '(Option Int Int)', '(Map String)')]
[None, None, None, None, None, None]
```

```fuga finding=E-DATEI-01@1
(File a :file "a.json" :type Color :else (rgb 1.0 1.0 1.0) :watch true)
(file a)
```

```fuga finding=E-DATEI-01@3
(defenum Form (Kreis Float))
(File b :file "b.json" :type Int :else 1 :watch true)
(File a :file "a.json" :type (List Form) :else (list Form) :watch true)
(file b)
```

```fuga finding=E-DATEI-01@1
(File a :file "a.txt" :type (Texture Color) :else 1 :watch true)
(ok? a)
```

```fuga clean value=true
(defenum Modus (Ruhe) (Sturm))
(File a :file "a.json" :type (Map String (Option Modus)) :else {} :watch true)
(= (get (file a) "nacht") (Some (Some (Sturm))))
;; @ 0 a {"nacht" (Some (Sturm))}
```

## Modell

```python
ALWAYS_IN_A_CELL = ('String', 'Int', 'Float', 'Bool', *CALENDAR)
ONLY_IN_JSON = ('Vec2', 'Vec3', 'List', 'Map')


def in_a_file(typ, found, cell=False, inside=()):
    """May a value of this type stand in a file, or in a cell of a table? None where no one knows a name in it."""
    head, args = (typ.text, ()) if is_name(typ) else (text_of(typ.items[0]), typ.items[1:]) if is_call(typ) else ('', ())
    if head in found.records:
        return not cell and (head in inside or every_of(in_a_file(f[1], found, False, inside + (head,)) for f in found.records[head][1]))
    if head in found.enums:
        return not any(found.enums[head][1].values())
    if head in ALWAYS_IN_A_CELL or head in ONLY_IN_JSON[:2] and not cell:
        return True
    if head == 'Result' and len(args) == 2:                                                   # what is wrong with a file is an Error (FAIL-27)
        return text_of(args[1]) == 'Error' and in_a_file(args[0], found, cell, inside)
    if head in ('List', 'Option', 'Result', 'Map') and len(args) != (2 if head == 'Map' else 1):
        return None                                                                           # TYPE-14
    if head in ('Option', 'Result') or head == 'List' and not cell:
        return in_a_file(args[0], found, cell, inside)
    if head == 'Map' and not cell:
        return text_of(args[0]) == 'String' and in_a_file(args[1], found, False, inside)
    return False if not head or head in KNOWN + BY_THE_CHECKER or head in LIBRARY_TYPES else None


BY_THE_CHECKER = ('List', 'Map', 'Pair', 'Events', 'Pool', 'Fn', 'Texture')     # types with types in them that no file holds here


def file_types(facts):
    """(declaration, path, type) of each File that names both and whose type can stand in a file."""
    for tree in declared(facts, 'File'):
        typ = option(read_parts(tree, 1)[1], ':type')
        if typ is not None and path_of(tree) is not None and in_a_file(typ, defined_in(facts)):
            yield tree, path_of(tree), typ


@rule('FILE-48')
def type_of_a_file(facts):
    for tree in declared(facts, 'File'):
        typ = option(read_parts(tree, 1)[1], ':type')
        if typ is not None and in_a_file(typ, defined_in(facts)) is False and not with_hole(typ):
            yield Finding('E-DATEI-01', tree.line, f'aus einer Datei wird kein {text_of(typ)}')
```
