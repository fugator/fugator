---
type: rule
id: READ-08
title: "Was kein Name ist"
status: proposed
decisions:
  - "[[ADR-0030]]"
---
# READ-08 Was kein Name ist

> `_` ist kein Name, und ein anderes Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt, auch nicht.

"`_` ist ein Loch, wo ein Ausdruck oder das Feld einer Deklaration stehen müsste" (`kern.md` 2 Nr. 13). Die Blätter, die mit einer Ziffer beginnen und keine Zahl sind, stehen im Korpus als Uhrzeit, Datum, Timecode und Bruch (`08:00`, `2026-12-24`, `00:03:20:00`, `2/60`).

```pycon
>>> [is_name(Atom(t, 1)) for t in ('_', '08:00', '2026-12-24', '00:03:20:00', '2/60', '1e5', '1.', '-3a', '12', '-3')]
[False, False, False, False, False, False, False, False, False, False]
>>> [is_name(Atom(t, 1)) for t in ('_x', 'x_', '__', 'a1', '-', '-x', '--3')]
[True, True, True, True, True, True, True]
```

Ein `let` bindet nur Namen ([[LET-01]]):

```fuga finding=E-FORM-03@1
(let [08:00 1]
  2)
```

Wo `_` als Ausdruck steht, hält das Modell an (Kasten `holes` in [[20-expressions]]); an der Stelle eines Namens im `let` und im `fn` bindet `_` nichts ([[LET-09]]). Ein Blatt wie `08:00` steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01` ([[READ-20]]). Welche Zeichen Ziffern sind, sagt [[READ-12]]; ein Blatt, das mit einem anderen Zeichen beginnt, das Unicode als Ziffer führt, ist nach [[READ-13]] auch kein Name.

## Modell

```python
def is_blank(node):
    return isinstance(node, Atom) and node.text == '_'


def begins_with_digit(node):
    """A leaf that begins with a digit, or with a minus and a digit; every number does."""
    return isinstance(node, Atom) and of_digits(node.text.removeprefix('-')[:1])
```
