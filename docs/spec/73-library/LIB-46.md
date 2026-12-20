---
type: rule
id: LIB-46
title: "`first` und `last` geben `Option`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-46 `first` und `last` geben `Option`

> `first` und `last` geben das erste und das letzte Element einer Liste als `(Some x)` und `(None)`, wenn sie leer ist.

Satz N46, die Antwort A auf Karte 3 ([[ADR-0088]]), wie Zugriff und Suche. `first` und `last` nehmen eine Liste und nichts sonst ([[DEFOP-34]]).

```fuga clean value=4
(match (first [4 5]) ((Some x) x) ((None) 0))
```

```fuga clean value=7
(or-else (last (list Int)) 7)
```

```fuga clean value=5
(or-else (last [4 5]) 0)
```

```fuga finding=E-AUFRUF-01@1
(first [1 2 3] :else 0)
```

```fuga clean value=3
(or-else (last [1 2 3]) 0)
```

## Modell

```python
list_signature('first', [LIST_T], option(T))
list_signature('last', [LIST_T], option(T))


@form('first')
def eval_first(node, env, run):
    (xs,) = [evaluate(a, env, run) for a in node.items[1:]]
    return some_or_none(elements(xs, node))


@form('last')
def eval_last(node, env, run):
    (xs,) = [evaluate(a, env, run) for a in node.items[1:]]
    return some_or_none(elements(xs, node)[-1:])
```
