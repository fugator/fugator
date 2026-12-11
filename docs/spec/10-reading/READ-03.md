---
type: rule
id: READ-03
title: "Keyword"
status: proposed
decisions:
  - "[[ADR-0030]]"
---
# READ-03 Keyword

> Ein Blatt, das mit `:` beginnt, ist ein Keyword.

```pycon
>>> [is_keyword(Atom(t, 1)) for t in (':a', ':tick', ':', ':a.b', 'a', '"a"', 'a:')]
[True, True, True, True, False, False, False]
```

Ein Keyword ist kein Name, ein `let` bindet es nicht ([[LET-01]]):

```fuga finding=E-FORM-03@1
(let [:a 1]
  2)
```

## Modell

```python
def is_keyword(node):
    return isinstance(node, Atom) and node.text.startswith(':')
```
