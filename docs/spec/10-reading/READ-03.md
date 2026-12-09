---
type: rule
id: READ-03
title: "Arten von Blättern"
status: interpretation
source: "v0.2 Syntax, Tabelle Lexik (Keyword); v0.2 Typen, Inferenz (\"sonst sind sie `Float` bzw. `Int`\"); alles Übrige nur aus dem Gebrauch im Korpus"
---
# READ-03 Arten von Blättern

> Ein Blatt, das mit `:` beginnt, ist ein Keyword. Ein Blatt in Anführungszeichen ist ein String. Ein Blatt aus Ziffern, mit höchstens einem Punkt dazwischen und höchstens einem Minus davor, ist eine Zahl: ohne Punkt `Int`, mit Punkt `Float`. `true` und `false` sind die beiden Werte von `Bool`. Jedes andere Blatt ist ein Name.

```pycon
>>> [is_number(Atom(t, 1)) for t in ('12', '-3', '0.5', '-0.5', '1.', '.5', '2/60', '08:00', '-', 'x1')]
[True, True, True, True, False, False, False, False, False, False]
>>> [is_name(Atom(t, 1)) for t in ('x1', '-', '-x', 'entered?', '|>', 'p.px')]
[True, True, True, True, True, True]
>>> [is_name(Atom(t, 1)) for t in ('2/60', '-3', ':tick', ':a', ':', 'true', '"a"')]
[False, False, False, False, False, False, False]
>>> [is_keyword(Atom(t, 1)) for t in (':a', ':tick', ':', 'a', '"a"')]
[True, True, True, False, False]
>>> [is_string(Atom(t, 1)) for t in ('"a"', 'a', ':a')], [is_bool(Atom(t, 1)) for t in ('true', 'false', 'True', '1')]
([True, False, False], [True, True, False, False])
>>> [is_call(t) for t in read('(f 1) [f 1] () ((f) 1) f')]
[True, False, False, False, False]
>>> is_number(read('(1)')[0]), is_name(read('(a)')[0])
(False, False)
```

## Modell

```python
def is_keyword(node):
    return isinstance(node, Atom) and node.text.startswith(':')


def is_string(node):
    return isinstance(node, Atom) and node.text.startswith('"')


def is_number(node):
    if not isinstance(node, Atom):
        return False
    digits = node.text[1:] if node.text.startswith('-') else node.text
    whole, dot, fraction = digits.partition('.')
    return whole.isdigit() and (fraction.isdigit() if dot else True)


def is_bool(node):
    return isinstance(node, Atom) and node.text in ('true', 'false')


def is_name(node):
    if not isinstance(node, Atom) or is_keyword(node) or is_string(node) or is_bool(node):
        return False
    digits = node.text[1:] if node.text.startswith('-') else node.text
    return not digits[:1].isdigit()


def is_call(node):
    return isinstance(node, Seq) and node.open == '(' and len(node.items) > 0 and isinstance(node.items[0], Atom)
```
