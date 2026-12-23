---
type: rule
id: FILE-57
title: "Eine leere Zelle"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-57 Eine leere Zelle

> Eine leere Zelle und eine, die am Ende ihrer Zeile fehlt, gelten wie ein fehlendes Feld, an einem `String` ohne `:else` als leerer Text.

Satz N57 zu P13 ([[ADR-0133]]). Zu P13.

```pycon
>>> termin = '(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))'
>>> read_file('termine.csv', 'um;was\n18:00', '(List Termin)', termin)
'[(Termin :um 18:00:00 :was "" :ort (None))]'
>>> read_file('termine.csv', 'um;was;ort\n18:00;;', '(List Termin)', termin)
'[(Termin :um 18:00:00 :was "" :ort (None))]'
>>> read_file('termine.csv', 'um;was\n;Führung', '(List Termin)', termin)
'termine.csv, Zeile 2: um fehlt'
>>> read_file('a.csv', 'n;s\n;', '(List A)', '(defrecord A (n Int :else 4) (s String :else "leer"))')
'[(A :n 4 :s "leer")]'
```

Leerzeichen allein sind an einem Text ein Text und sonst nichts:

```pycon
>>> read_file('a.csv', 'n;s;t\n  ; ;  ', '(List A)', '(defrecord A (n (Option Int)) (s String) (t (Option String)))')
'[(A :n (None) :s " " :t (Some "  "))]'
```

In JSON ist ein leerer Text ein Text, und ein Text, der fehlt, fehlt:

```pycon
>>> read_file('a.json', '{"s": ""}', 'A', '(defrecord A (s String))'), read_file('a.json', '{}', 'A', '(defrecord A (s String))')
('(A :s "")', 'a.json, Zeile 1: s fehlt')
>>> read_file('a.json', '{"s": ""}', 'A', '(defrecord A (s (Option String)))')
'(A :s (Some ""))'
```

## Modell

```python
def is_blank(part, typ):
    """Is this a cell with nothing in it? Space at the edge of a cell counts only at a String."""
    while is_call(typ):
        typ = typ.items[1]
    return part.kind == 'cell' and (part.value if text_of(typ) == 'String' else part.value.strip(WHITE_SPACE)) == ''
```
