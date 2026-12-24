---
type: rule
id: FILE-61
title: "Vom Teil zum Wert"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-61 Vom Teil zum Wert

> Aus einer Zelle und aus einem Wert in JSON wird ein Wert, wie die Tabelle unten sagt.

Satz N61 zu P13 ([[ADR-0133]]). Die Tabelle steht in [[87-files]] über den Regeln dieses Abschnitts. Zellen:

```pycon
>>> def cells(typ, separator, *texts):
...     return [read_file('a.csv', f'x{separator}n{chr(10)}{text}{separator}0', '(List A)', f'(defenum Modus (Ruhe) (Sturm-Flut)) (defrecord A (x {typ}))').partition(': ' if '‚' in text else 'x ')[2][:-2] for text in texts]
>>> cells('Int', ';', '12', '-3', ' 7 ', '2147483647')
['12', '-3', '7', '2147483647']
>>> cells('Float', ';', '21.5', '21,5', '12', ' -0,5 '), cells('Float', ',', '21.5')
(['21.5', '21.5', '12.0', '-0.5'], ['21.5'])
>>> cells('Bool', ';', 'true', 'WAHR', '1', 'False', 'falsch', '0')
['true', 'true', 'true', 'false', 'false', 'false']
>>> cells('Modus', ';', 'Ruhe', 'sturm flut', ' STURM_FLUT')
['(Ruhe)', '(Sturm-Flut)', '(Sturm-Flut)']
>>> cells('Date', ';', '2026-12-24', '24.12.2026'), cells('TimeOfDay', ';', '8:30 '), cells('WallTime', ';', '22.12.2026 19:47', '1797965241')
(['2026-12-24', '2026-12-24'], ['08:30:00'], ['2026-12-22T18:47:00Z', '2026-12-22T18:47:21Z'])
>>> cells('String', ';', ' a '), cells('(Option Int)', ';', '3'), cells('(Result Int)', ';', '3')
(['" a "'], ['(Some 3)'], ['(Ok 3)'])
```

Was in keiner Zelle ein Wert dieses Typs ist:

```pycon
>>> def wrong(typ, separator, *texts):
...     return [text for text in texts if 'Zeile 2: ‚' not in read_file('a.csv', f'x{separator}n{chr(10)}"{text}"{separator}0', '(List A)', f'(defenum Modus (Ruhe) (An) (A-n)) (defrecord A (x {typ}))')]
>>> wrong('Int', ';', '12.0', '1,5', '1e3', 'zwölf', '2147483648', '-2147483649')
[]
>>> wrong('Float', ',', '21,5', '1e3', 'x', '1' + '0' * 39), wrong('Float', ';', '1.234,5', '1,5,')
([], [])
>>> wrong('Bool', ';', 'ja', '2'), wrong('Modus', ';', 'Sturm', 'an'), wrong('Date', ';', '03/04/2026'), wrong('TimeOfDay', ';', '19:3o'), wrong('WallTime', ';', '19:47')
([], [], [], [], [])
```

JSON:

```pycon
>>> def values(typ, *texts):
...     return [read_file('a.json', text, typ, '(defenum Modus (Ruhe) (Sturm-Flut)) (defrecord P (x Int))') for text in texts]
>>> values('Int', '12', '12.0', '1.2e1', '-3'), values('Float', '21.5', '21', '1e-3', '-0')
(['12', '12', '12', '-3'], ['21.5', '21.0', '0.0010000000474974513', '-0.0'])
>>> values('Bool', 'true', 'false'), values('(Option String)', '" a "', 'null'), values('Modus', '"sturm-flut"')
(['true', 'false'], ['(Some " a ")', '(None)'], ['(Sturm-Flut)'])
>>> values('WallTime', '1797965241123', '1.797965241123e12', '"1797965241"', '"2026-12-22T19:47:21Z"')
['2026-12-22T18:47:21.123Z', '2026-12-22T18:47:21.123Z', '2026-12-22T18:47:21Z', '2026-12-22T19:47:21Z']
>>> values('Date', '"24.12.2026"'), values('TimeOfDay', '"18:30"'), values('Vec2', '[1, 0.5]'), values('Vec3', '[1, 2, 3]')
(['2026-12-24'], ['18:30:00'], ['(1.0 0.5)'], ['(1.0 2.0 3.0)'])
>>> values('(List P)', '[{"x": 1}, {"X": 2}]'), values('(Map String Int)', '{"b": 1, "a": 2}'), values('(Option (List Int))', '[]')
(['[(P :x 1)|(P :x 2)]'], ['{"b" 1 "a" 2}'], ['(Some [])'])
```

```pycon
>>> def values(typ, *texts):
...     return [read_file('a.json', text, typ, '(defenum Modus (Ruhe) (Sturm-Flut))') for text in texts]
>>> def refused(typ, *texts):
...     return [text for text, value in zip(texts, values(typ, *texts)) if not value.startswith('a.json, Zeile 1: ')]
>>> refused('Int', '12.5', '2147483648', '"12"', 'null', '1e10'), refused('Float', '1e39', '"21.5"', 'true'), refused('Bool', '1', '"true"', 'null')
([], [], [])
>>> refused('WallTime', '"19:47"', '" 1797965241"', 'true', '1e30'), refused('Date', '20261224'), refused('Modus', '1'), refused('(Option String)', '1')
([], [], [], [])
>>> refused('Vec2', '[1]', '[1, 2, 3]', '["1", 2]', '1'), refused('(Map String Int)', '[]', '{"a": 1, "a": 2}', '{"a": "1"}'), refused('(List Int)', '{}', '1')
([], [], [])
>>> values('(Map String Int)', '{"a": 1, "a": 2}')
['a.json, Zeile 1: ein Objekt nennt einen Schlüssel zweimal']
```

In JSON ist nur `null` die leere `Option`, und ein `Int` hat kein Komma:

```pycon
>>> read_file('a.json', '[true, null, false]', '(List (Option Bool))', '')
'[(Some true)|(None)|(Some false)]'
>>> read_file('a.csv', 'n;m\n3,0;1', '(List A)', '(defrecord A (n Int) (m Int))')
'a.csv, Zeile 2: ‚3,0‘ ist keine ganze Zahl'
```

## Modell

```python
def value_of(typ, part, r):
    """The value of this type that stands at a place of a file."""
    head, args = (typ.text, ()) if is_name(typ) else (typ.items[0].text, typ.items[1:])
    if head in r.found.records:
        value, what = record_in(head, part, r), f'kein {written_name(head)}'
    elif head in r.found.enums:
        value, what = case_in(head, part, r), f'kein Fall von {written_name(head)}'
    else:
        value, what = IN_A_FILE[head][0](part, args, r), IN_A_FILE[head][1]
    if value is None:
        raise Unreadable(part.line, f'{standing(part)} ist {what}')
    return value


def text_in(part):
    """The text of a cell, without space at its edges, or a text in JSON; an empty one where there is neither."""
    return part.value.strip(WHITE_SPACE) if part.kind == 'cell' else part.value if part.kind == 'text' else ''


def number_in(part, comma=False):
    """The number in a cell or in JSON as exact gives it; None where there is none. comma: one may stand for the point."""
    if part.kind == 'number':
        return json_number(part.value)
    text = text_in(part).replace(',', '.') if comma else text_in(part)
    return exact(text) if part.kind == 'cell' and is_number(Atom(text, part.line)) else None


def whole_in(part, args, r):
    found = number_in(part)
    if found is None or part.kind == 'cell' and '.' in part.value or found[0] % found[1]:
        return None
    n = found[0] // found[1] * (-1 if found[2] else 1)
    return n if INT_MIN <= n <= INT_MAX else None


def float_in(part, args, r):
    found = number_in(part, r.separator != ',')
    return None if found is None or nearest(*found[:2]) == INFINITY else rounded(*found, part.value)


TRUE_OR_FALSE = {'true': True, 'wahr': True, '1': True, 'false': False, 'falsch': False, '0': False}


def truth_in(part, args, r):
    return part.value if part.kind == 'word' else TRUE_OR_FALSE.get(text_in(part).lower()) if part.kind == 'cell' else None


def case_in(enum, part, r):
    """The case whose name stands there; None where it could be two."""
    found = [case for case in r.found.enums[enum][1] if folded(written_name(case)) == folded(text_in(part))]
    return Case(found[0], ()) if len(found) == 1 else None


def moment_in(part, args, r):
    return moment_counted(*json_number(part.value)) if part.kind == 'number' else moment_written(text_in(part), r.zone)


def vector_in(n):
    def read_vector(part, args, r):
        if part.kind != 'list' or len(part.value) != n:
            return None
        return Vector(tuple(value_of(type_tree('Float'), p, r) for p in part.value))
    return read_vector


def list_in(part, args, r):
    return Items(value_of(args[0], p, r) for p in part.value) if part.kind == 'list' else None


def map_in(part, args, r):
    if part.kind != 'object':
        return None
    if len({name for name, p in part.value}) < len(part.value):
        raise Unreadable(part.line, 'ein Objekt nennt einen Schlüssel zweimal')
    return map_value([(name, value_of(args[1], p, r)) for name, p in part.value])


def option_in(part, args, r):
    return Case('None', ()) if part.kind == 'word' and part.value is None else Case('Some', (value_of(args[0], part, r),))


IN_A_FILE = {             # type -> (function(part, the types in it, reading) -> the value or None, what a part without one is not)
    'String': (lambda part, args, r: part.value if part.kind in ('cell', 'text') else None, 'kein Text'),
    'Int': (whole_in, 'keine ganze Zahl'), 'Float': (float_in, 'keine Zahl'), 'Bool': (truth_in, 'weder wahr noch falsch'),
    'WallTime': (moment_in, 'kein Zeitpunkt'), 'Date': (lambda part, args, r: any_day_written(text_in(part)), 'kein Datum'),
    'TimeOfDay': (lambda part, args, r: any_time_written(text_in(part)), 'keine Uhrzeit'),
    'Vec2': (vector_in(2), 'kein Vec2'), 'Vec3': (vector_in(3), 'kein Vec3'),
    'List': (list_in, 'keine Liste'), 'Map': (map_in, 'kein Objekt'), 'Option': (option_in, ''),
}
```
