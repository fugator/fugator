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

`0` bis `9` sind Ziffern. Ob auch andere Zeichen Ziffern sind, die Unicode als Ziffer führt, etwa `²` oder `١٢`, fragt [[NR-51]]. Wo die Art eines Blattes von der Antwort abhängt, hält das Lesen an, sobald der ganze Text gelesen ist (`ask_digits`); die Beispiele stehen bei der Frage.

## Modell

```python
DIGITS = '0123456789'


def is_number(node):
    if not isinstance(node, Atom):
        return False
    digits = node.text[1:] if node.text.startswith('-') else node.text
    whole, dot, fraction = digits.partition('.')
    return of_digits(whole) and (of_digits(fraction) if dot else True)


def of_digits(text):
    """Whether text is a row of the digits 0 to 9, at least one long."""
    return text != '' and all(c in DIGITS for c in text)


def ask_digits(text, trees):
    """Whether a character Unicode calls a digit, other than 0 to 9, is one, asks NR-51. Where the kind of a leaf
    depends on the answer, reading stops, but only once the whole text is read, so that a wrong bracket is found."""
    if text.isascii():                                   # no character of it is a digit but 0 to 9
        return
    for node in leaves(trees):
        if kinds_by_digits(node) != kinds_by_digits(widest(node)):
            open_question('NR-51', f'Blatt {node.text} in Zeile {node.line}')


def leaves(trees):
    for node in trees:
        if isinstance(node, Seq):
            yield from leaves(node.items)
        else:
            yield node


def widest(node):
    """The leaf with every character that may be a digit written as 0."""
    return Atom(''.join('0' if may_be_digit(c) else c for c in node.text), node.line)


def may_be_digit(c):
    """What Unicode calls a digit, and every character beyond ASCII this Python cannot print, among them each one
    its Unicode tables do not know yet: an older Python must not take a newer digit for a letter."""
    return c.isdigit() or not (c.isascii() or c.isprintable())


def kinds_by_digits(node):
    """What READ-06 and READ-08 say of a leaf; nothing else in the model asks which characters are digits."""
    return is_number(node), begins_with_digit(node)
```
