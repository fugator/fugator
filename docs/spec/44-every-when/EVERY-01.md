---
type: rule
id: EVERY-01
title: "Schreibweise"
status: proposed
source: "kern 7 Nr. 9 (E14)"
---
# EVERY-01 Schreibweise

> `(every-when c körper)`

`c` ist die Bedingung. Der Körper ist wie bei `let` eine Folge von Ausdrücken ([[LET-05]]); mehr als einen kennt das Modell noch nicht (Kasten `effects` in [[30-names]]). Jede andere Gestalt ist ein Fehler ([[FORM-01]]).

```pycon
>>> condition, body = every_when_parts(read('(every-when (< 1 2) 3)')[0])
>>> text_of(condition), [text_of(e) for e in body]
('(< 1 2)', ['3'])
>>> [text_of(e) for e in every_when_parts(read('(every-when c (+ a 1) 2)')[0])[1]]
['(+ a 1)', '2']
>>> [every_when_parts(tree) for tree in read('(every-when) (every-when true)')]
[None, None]
```

```fuga finding=E-FORM-03@2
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
