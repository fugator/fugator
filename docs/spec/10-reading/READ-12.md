---
type: rule
id: READ-12
title: "Ziffern"
status: proposed
decisions:
  - "[[ADR-0050]]"
---
# READ-12 Ziffern

> Nur 0 bis 9 sind Ziffern.

Das sind die Ziffern, von denen [[READ-06]] und [[READ-08]] sprechen. Andere Zeichen, die Unicode als Ziffer führt, sind keine: weder die Zeichen anderer Schriften für 0 bis 9 (`١٢` arabisch-indisch, `१२` Devanagari) noch die breiten (`１２`), hochgestellten (`²`) und eingekreisten (`①`) Formen. Ein Blatt, das mit einem von ihnen beginnt, ist nach [[READ-13]] trotzdem kein Name.

```pycon
>>> [of_digits(t) for t in ('0', '0123456789', '007')]
[True, True, True]
>>> [of_digits(t) for t in ('١٢', '१२', '１２', '²', '①', '1٢', '')]
[False, False, False, False, False, False, False]
>>> [is_number(Atom(t, 1)) for t in ('12', '١٢', '1٢', '１２', '2³¹', '-١')]
[True, False, False, False, False, False]
```

Ein Blatt, in dem auf eine Ziffer ein anderes Zeichen folgt, das Unicode als Ziffer führt, ist keine Zahl. Es beginnt mit einer Ziffer und ist daher auch kein Name ([[READ-08]]), sondern ein Blatt wie `08:00`, in einem Ausdruck `E-BLATT-01` ([[READ-20]]):

```fuga finding=E-BLATT-01@1
(+ 1 1٢)
```

```fuga clean value=13
(+ 1 12)
```

## Modell

```python
DIGITS = '0123456789'


def of_digits(text):
    """Whether text is a row of the digits 0 to 9, at least one long."""
    return text != '' and all(c in DIGITS for c in text)
```
