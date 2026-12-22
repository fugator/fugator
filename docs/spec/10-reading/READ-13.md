---
type: rule
id: READ-13
title: "Was Unicode sonst als Ziffer führt"
status: decided
decisions:
  - "[[ADR-0050]]"
---
# READ-13 Was Unicode sonst als Ziffer führt

> Ein Blatt, das mit einem anderen Zeichen, das Unicode als Ziffer führt, oder mit einem Minus und einem solchen Zeichen beginnt, ist auch kein Name.

Als Ziffer führt Unicode ein Zeichen, dessen Numeric_Type Decimal oder Digit ist: die Zeichen anderer Schriften für 0 bis 9 (`١٢` arabisch-indisch, `१२` Devanagari) und die breiten (`１２`), hochgestellten (`²`) und eingekreisten (`①`) Formen. Zahlzeichen wie `½` und `Ⅻ` führt es nicht als Ziffer. Welche Fassung von Unicode gilt, sagt [[READ-15]]. Ein solches Blatt ist keine Zahl ([[READ-12]]) und kein Name, also ein Blatt wie `08:00`; in einem Ausdruck ist es `E-BLATT-01` ([[READ-21]]).

```pycon
>>> [is_name(Atom(t, 1)) for t in ('١٢', '²', '१२', '１２', '①', '-١', '²x', '١a', '-²x')]
[False, False, False, False, False, False, False, False, False]
>>> [is_name(Atom(t, 1)) for t in ('x²', 'x١', 'π', '½', 'Ⅻ', '-x²')]
[True, True, True, True, True, True]
```

Ein `let` bindet nur Namen ([[LET-01]]):

```fuga finding=E-FORM-03@1
(let [١٢ 3] ١٢)
```

```fuga finding=E-FORM-03@1
(let [²x 1] ²x)
```

```fuga finding=E-FORM-03@1
(let [-١ 3] -١)
```

```fuga clean value=3
(let [x١ 3] x١)
```

```fuga clean value=3
(let [½ 3] ½)
```

Als Ausdruck meldet der Prüfer ein solches Blatt mit `E-BLATT-01` ([[READ-21]]), auch in einem Zweig, der nie läuft:

```fuga finding=E-BLATT-01@1
(let [a ١٢] a)
```

```fuga finding=E-BLATT-01@1
(if false ² 1)
```

```fuga finding=E-BLATT-01@1
-١
```

Einen Fehler, den der Prüfer ohne das Blatt fände, findet er auch so: `(let [a 1 a 2] ١٢)` gibt `E-NAME-02`, und `١٢` selbst meldet er mit `E-BLATT-01` ([[READ-21]]), wie `08:00`.

Welche Zeichen Unicode als Ziffer führt, weiß das Modell aus den Tabellen seines Python, und die kennen nur eine Fassung von Unicode ([[READ-15]]). Beginnt ein Blatt mit einem Zeichen jenseits von ASCII, das dieses Python nicht drucken kann, auch nach einem Minus, hält das Modell an, sobald der ganze Text gelesen ist (Kasten `unicode` in [[10-reading]]):

```pycon
>>> read('(f \ue000)')
Traceback (most recent call last):
    ...
NotModelled: unicode: Zeichen U+E000 am Anfang eines Blattes in Zeile 1
>>> read('(f -\ue000)')
Traceback (most recent call last):
    ...
NotModelled: unicode: Zeichen U+E000 am Anfang eines Blattes in Zeile 1
>>> [text_of(t) for t in read('(f x\ue000)')]
['(f x\ue000)']
```

## Modell

```python
def begins_with_other_digit(node):
    """A leaf that begins with a character Unicode calls a digit, other than 0 to 9, or with a minus and one."""
    first = node.text.removeprefix('-')[:1] if isinstance(node, Atom) else ''
    return first.isdigit() and not of_digits(first)


def know_digits(text, trees):
    """Which characters are digits, the model knows from the Unicode tables of its Python (box unicode)."""
    if text.isascii():                                   # no leaf begins with a character beyond ASCII
        return
    for node in leaves(trees):
        first = after_minus(node.text)[:1]               # after -, or after another minus sign (READ-22)
        if first and not (first.isascii() or first.isprintable()):
            not_modelled('unicode', f'Zeichen U+{ord(first):04X} am Anfang eines Blattes in Zeile {node.line}')


def leaves(trees):
    for node in trees:
        if isinstance(node, Seq):
            yield from leaves(node.items)
        else:
            yield node
```
