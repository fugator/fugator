---
type: rule
id: DATA-25
title: "`drop`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-25 `drop`

> `(drop xs n)` ist die Liste `xs` ohne ihre ersten `n` Elemente, leer, wenn sie nicht mehr hat, und ganz, wenn `n` kleiner als 1 ist.

Satz N83 zu P19 ([[ADR-0112]]), das Gegenstück zu `take` ([[LIB-50]]).

```fuga clean value=[2|3]
(drop [1 2 3] 1)
```

```fuga clean value=[]
(drop [1 2 3] 5)
```

```fuga clean value=[1|2|3]
(drop [1 2 3] -1)
```

`take` und `drop` mit derselben Zahl geben zusammen die ganze Liste:

```fuga clean value=[1|2|3]
(append (take [1 2 3] 2) (drop [1 2 3] 2))
```

```fuga finding=E-TYP-07@1
(count (drop "Anna" 1))
```

## Modell

```python
data_signature('drop', [LIST_T, INT], LIST_T)


@form('drop')
def eval_drop(node, env, run):
    xs, n = library_values('drop', node, env, run)
    return Items(elements(xs, node)[max(n, 0):])
```
