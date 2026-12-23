---
type: rule
id: FILE-55
title: "Ein Feld, das fehlt"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-55 Ein Feld, das fehlt

> Fehlt ein Feld, gilt sein `:else` und an einer `Option` `(None)`; hat es keines, lässt sich der Record nicht lesen.

Satz N55 zu P13 ([[ADR-0133]]). Zu P13. `:else` an einem Feld gibt damit auch hier den Wert, den ein Swap einem neuen Feld gibt ([[REC-02]]):

```pycon
>>> messung = '(defrecord Messung (temp Float) (wind Float :else 0.5) (ort (Option String)) (serie (List Int) :else (list 7)))'
>>> read_file('a.json', '{"temp": 21.5}', 'Messung', messung)
'(Messung :temp 21.5 :wind 0.5 :ort (None) :serie [7])'
>>> read_file('a.json', '{"wind": 3}', 'Messung', messung)
'a.json, Zeile 1: temp fehlt'
```

Steht `null` da, fehlt das Feld nicht; nur an einer `Option` ist das ein Wert:

```pycon
>>> messung = '(defrecord Messung (temp Float) (wind Float :else 0.5) (ort (Option String)))'
>>> read_file('a.json', '{"temp": 1, "ort": null}', 'Messung', messung)
'(Messung :temp 1.0 :wind 0.5 :ort (None))'
>>> read_file('a.json', '{"temp": 1,\n "wind": null}', 'Messung', messung)
'a.json, Zeile 2: ‚null‘ ist keine Zahl'
```

Trägt eine `Option` ein `:else`, gilt das; ein Name zu viel für ein Feld lässt sich nicht lesen:

```pycon
>>> read_file('a.json', '{}', 'A', '(defrecord A (n (Option Int) :else (Some 3)))')
'(A :n (Some 3))'
>>> read_file('a.json', '{"n": 1, "N": 2}', 'A', '(defrecord A (n Int))')
'a.json, Zeile 1: n steht zweimal da'
```

## Modell

```python
def record_in(name, part, r):
    """The record an object or a row writes, each field from the part whose name means it; None where there is neither."""
    if part.kind != 'object':
        return None
    fields = []
    for f, typ, options in r.found.records[name][1]:
        parts = [p for n, p in part.value if folded(n) == folded(f.text)]
        if len(parts) > 1:
            raise Unreadable(part.line, f'{f.text} steht zweimal da')
        there = parts and not is_blank(parts[0], typ)
        fields.append((f.text, value_of(typ, parts[0], r) if there else without(f.text, typ, options, bool(parts), part.line, r)))
    return Record(name, tuple(fields))


def without(name, typ, options, blank, line, r):
    """What a field holds that is not there; blank: there is a cell for it, with nothing in it."""
    if ':else' in options:
        return beside(r.trees, options[':else'])
    if is_form(typ, 'Option'):
        return Case('None', ())
    if blank and text_of(typ) == 'String':
        return ''                                                                             # FILE-57
    raise Unreadable(line, f'{name} fehlt')


def beside(trees, node):
    """The value of an expression of a definition, computed as one more expression of the program."""
    written = behind(trees, node)
    return evaluate(written.items[1], defined_env(trees), Run({}, {}, types=types_of(trees + (written,))))
```
