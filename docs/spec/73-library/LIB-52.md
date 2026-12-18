---
type: rule
id: LIB-52
title: "`drop-last`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-52 `drop-last`

> `(drop-last xs)` ist `xs` ohne sein letztes Element.

Satz N52 zu P15 ([[ADR-0088]]). `drop-last` nimmt eine Liste und nichts sonst ([[DEFOP-34]]); so schreibt es das alte `27-bloom`.

```fuga clean value=[1|2]
(drop-last [1 2 3])
```

```fuga finding=E-AUFRUF-01@1
(drop-last [1 2 3] 1)
```

## Modell

```python
list_signature('drop-last', [LIST_T], LIST_T)


@form('drop-last')
def eval_drop_last(node, env, run):
    (xs,) = [evaluate(a, env, run) for a in node.items[1:]]
    return Items(elements(xs, node)[:-1])
```
