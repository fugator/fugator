---
type: rule
id: READ-06
title: "Zahl"
status: proposed
decisions:
  - "[[ADR-0030]]"
---
# READ-06 Zahl

> Ein Blatt aus Ziffern, mit höchstens einem Punkt dazwischen und höchstens einem Minus davor, ist eine Zahl.

Welchen Typ eine Zahl hat, sagen [[NUM-08]] und [[NUM-09]].

```pycon
>>> [is_number(Atom(t, 1)) for t in ('12', '-3', '0.5', '-0.5', '007')]
[True, True, True, True, True]
>>> [is_number(Atom(t, 1)) for t in ('1.', '.5', '-.5', '1e5', '0x10', '1_000', '1.2.3', '--3', '3-', '1-2', '2/60', '08:00', '-', 'x1')]
[False, False, False, False, False, False, False, False, False, False, False, False, False, False]
>>> is_number(read('(1)')[0])
False
```

Führende Nullen ändern nichts:

```fuga clean value=7
007
```

```fuga clean value=-0.5
-0.5
```

Welche Zeichen Ziffern sind, sagt [[READ-12]]: nur `0` bis `9`. `١٢` und `²` sind also keine Zahlen, und nach [[READ-13]] sind sie auch keine Namen.

Ob außer `.` auch `٫` ein Punkt ist, das Dezimalzeichen der arabischen Schrift, fragt [[NR-53]]. An einem Blatt mit `٫`, das kein String und kein Keyword ist, hält das Lesen an, sobald der ganze Text gelesen ist (`ask_point`); die Beispiele stehen bei der Frage.

## Modell

```python
def is_number(node):
    if not isinstance(node, Atom):
        return False
    digits = node.text[1:] if node.text.startswith('-') else node.text
    whole, dot, fraction = digits.partition('.')
    return of_digits(whole) and (of_digits(fraction) if dot else True)


def ask_point(trees):
    """Whether U+066B, the Arabic decimal separator, is a point like '.', asks NR-53."""
    for node in leaves(trees):
        if '\u066b' in node.text and not (is_string(node) or is_keyword(node)):
            open_question('NR-53', f'Blatt {node.text} in Zeile {node.line}')
```
