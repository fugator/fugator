---
type: rule
id: COLL-10
title: "range liefert die Zahlen von 0 bis n − 1"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-10 `range` liefert die Zahlen von 0 bis n − 1

> `(range n)` liefert die ganzen Zahlen von 0 bis n − 1 in aufsteigender Folge.

N11 ([[ADR-0052]], P1). Das Ergebnis ist eine `Seq` ([[COLL-06]]):

```fuga clean value=[0|1|2]
(range 3)
```

```fuga clean value=[]
(range 0)
```

Eine Zahl unter null zählt wie null ([[COLL-11]]). `n` ist eine ganze Zahl; was `range` mit einem `Float` macht, sagen die Typen, und das Modell hält an:

```fuga clean open=signatures
(range 2.5)
```

## Modell

```python
@form('range')
def eval_range(node, env, run):
    n = evaluate(call_parts(node)[0][0], env, run)
    if not is_int(n):
        not_modelled('signatures', f'range mit {show_value(n)} in Zeile {node.line}')
    return as_seq(list_of(int)(range(max(n, 0))))
```
