---
type: rule
id: EVERY-01
title: "Schreibweise"
status: decided
decisions:
  - "[[ADR-0080]]"
---
# EVERY-01 Schreibweise

> Ein `every-when` hat die Gestalt `(every-when c körper)`: eine Bedingung `c`, danach einen Körper.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`(every-when c körper)`“, mit der Quelle kern 7 Nr. 9 (E14). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

`c` ist die Bedingung. Der Körper ist wie bei `let` eine Folge von Ausdrücken ([[LET-05]], [[LET-12]]). Jede andere Gestalt ist ein Fehler ([[FORM-01]]).

```pycon
>>> condition, body = every_when_parts(read('(every-when (< 1 2) 3)')[0])
>>> text_of(condition), [text_of(e) for e in body]
('(< 1 2)', ['3'])
>>> [text_of(e) for e in every_when_parts(read('(every-when c (+ a 1) 2)')[0])[1]]
['(+ a 1)', '2']
>>> [every_when_parts(tree) for tree in read('(every-when) (every-when true)')]
[None, None]
```

```fuga finding=E-FORM-03@2,E-TYP-08@1
(+ 1 2)
(every-when true)
```

```fuga finding=E-FORM-03
(every-when)
```

```fuga clean value=3
(every-when true 3)
```

## Modell

```python
def every_when_parts(node):
    """The condition and the body of an every-when; None if it is not written as one."""
    if len(node.items) < 3:
        return None
    return node.items[1], node.items[2:]
```
