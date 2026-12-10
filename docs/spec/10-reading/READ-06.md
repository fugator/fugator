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

`0` bis `9` sind Ziffern. Ob auch andere Zeichen Ziffern sind, die Unicode als Ziffer führt, etwa `²` oder `١٢`, fragt [[NR-51]]. Wo die Art eines Blattes von der Antwort abhängt, hält schon das Lesen an (`leaf`); die Beispiele stehen bei der Frage.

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


def leaf(text, line):
    """A leaf as the reader gives it. Whether a character Unicode calls a digit, other than 0 to 9, is one, asks
    NR-51; where the kind of the leaf depends on the answer, reading stops."""
    if not text.isascii():                                                    # only then can it hold one
        widest = Atom(''.join('0' if c.isdigit() else c for c in text), line)    # every such character a digit
        if kinds_by_digits(Atom(text, line)) != kinds_by_digits(widest):
            open_question('NR-51', f'Blatt {text} in Zeile {line}')
    return Atom(text, line)


def kinds_by_digits(node):
    """What READ-06 and READ-08 say of a leaf; nothing else in the model asks which characters are digits."""
    return is_number(node), begins_with_digit(node)
```
