---
type: rule
id: FILE-77
title: "Ein Protokoll"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-FORM-03
---
# FILE-77 Ein Protokoll

> `(CsvLog p :file pfad :type R)` nimmt Nachrichten vom Typ `R`, einem Record, und hängt für jede eine Zeile an die Datei; ohne `:type` ist es `E-FORM-03`.

Satz N77 zu F7 ([[ADR-0133]]). Der Knopf zählt Besucher; für den in Tick 2 steht danach eine Zeile da:

```pycon
>>> programm = '''(Gpio knopf :pin 17)
... (defrecord Besuch (nummer Int) (ort String) (dauer Float))
... (CsvLog protokoll :file "besucher.csv" :type Besuch)
... (for-each [_ (port knopf pressed)]
...   (send (Besuch :nummer 1 :ort "Halle 2, Süd" :dauer 3.5) -> protokoll))
... ;; @ 0 wall-clock 2026-12-22T18:00:03+01:00
... ;; @ 2 knopf pressed'''
>>> print(log_file(programm, 3, 'protokoll')['besucher.csv'], end='')
time,nummer,ort,dauer
2026-12-22 18:00:03,1,"Halle 2, Süd",3.5
>>> print(log_file(programm, 1, 'protokoll')['besucher.csv'], end='')
time,nummer,ort,dauer
```

```fuga clean value=true
(Gpio knopf :pin 17)
(defrecord Besuch (nummer Int) (ort String) (dauer Float))
(CsvLog protokoll :file "besucher.csv" :type Besuch)
(ok? protokoll)
```

Eine Nachricht mit einer Zahl, die nicht endlich ist, wird auch einem `CsvLog` nicht gesendet ([[DEVICE-99]]); für sie steht keine Zeile da. `x` ist in Tick 2 Unendlich:

```pycon
>>> programm = '''(defrecord Wert (x Float))
... (CsvLog buch :file "werte.csv" :type Wert)
... (let [t (+ (prev t 0) 1)]
...   (when true (send (Wert :x (if (= t 2) (/ 1.0 0.0) (float t))) -> buch)))
... ;; @ 0 wall-clock 2026-12-22T18:00:03+01:00'''
>>> print(log_file(programm, 3, 'buch')['werte.csv'], end='')
time,x
2026-12-22 18:00:03,1.0
2026-12-22 18:00:03,3.0
```

Es nimmt nur Records seines Typs, und ohne `:type` weiß es nicht, welche:

```fuga finding=E-TYP-09@4
(Gpio knopf :pin 17)
(defrecord Besuch (nummer Int) (ort String) (dauer Float))
(CsvLog protokoll :file "besucher.csv" :type Besuch)
(send 1 -> protokoll)
```

```fuga finding=E-FORM-03@1
(CsvLog protokoll :file "besucher.csv")
(send 1 -> protokoll)
```

```fuga finding=E-PORT-04@4
(Gpio knopf :pin 17)
(defrecord Besuch (nummer Int) (ort String) (dauer Float))
(CsvLog protokoll :file "besucher.csv" :type Besuch)
(output protokoll (Besuch :nummer 1 :ort "" :dauer 0.0))
```

## Modell

```python
def type_of_log(tree):
    """What a CsvLog takes: the records its :type names; nothing where another rule reports the declaration."""
    typ = option(read_parts(tree, 1)[1], ':type')
    return () if typ is None or not is_name(typ) else (typ.text,)


MESSAGES['CsvLog'] = type_of_log


def types_of_logs(t):
    """A type only the library knows stops the model at the declaration (type_from in 54-types)."""
    for tree in declared(t.facts, 'CsvLog'):
        for name in type_of_log(tree):
            type_from(option(read_parts(tree, 1)[1], ':type'), t)


DEFINE.append(types_of_logs)


@rule('FILE-77')
def log_complete(facts):
    for tree in declared(facts, 'CsvLog'):
        if option(read_parts(tree, 1)[1], ':type') is None:
            yield Finding('E-FORM-03', tree.line, f'dem CsvLog {given_name(tree)} fehlt :type')


def row_of(tree, record, islands, at):
    """The line of a CsvLog for a record sent at this time."""
    first = [text_in_a_cell(wall_at(turn_at(islands, at), 'die Spalte time')[0], tree, islands, at)] if has_time(tree, islands.trees) else []
    return line_of(tree, first + [text_in_a_cell(value, tree, islands, at) for f, value in record.fields])


def text_in_a_cell(value, tree, islands, at):
    """What the host writes into a cell for a value: what stands in an Option, nothing for (None)."""
    if isinstance(value, Case) and value.name in ('Some', 'None'):
        return ''.join(text_in_a_cell(v, tree, islands, at) for v in value.payload)
    text = text_of_value(value, turn_at(islands, at))
    return text.replace('.', ',') if isinstance(value, float) and separator_at(tree) == ';' else text        # FILE-84
```
