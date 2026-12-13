---
type: rule
id: COLL-50
title: "sum, count, any und all über eine leere Sammlung"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-50 `sum`, `count`, `any` und `all` über eine leere Sammlung

> Über eine leere Sammlung ergeben `sum` und `count` 0, `any` falsch und `all` wahr; diese vier haben kein `:else`.

Der erste Satz von Z13 ([[ADR-0052]]). Die 0 von `sum` hat den Typ der Elemente:

```fuga clean value=0
(sum (list Int))
```

```fuga clean value=0.0
(sum (list Float))
```

```fuga clean value=0
(count (list Int))
```

```fuga clean value=false
(any (list Bool))
```

```fuga clean value=true
(all (list Bool))
```

Was `sum` über eine leere Sammlung ergibt, deren Elemente keine Zahlen sind, sagen die Typen, und das Modell hält an (Abschnitt „Aggregate“ in [[64-collections]]):

```fuga clean open=signatures
(sum (list Bool))
```

Über eine Sammlung, die nicht leer ist:

```fuga clean value=true
(any [false true])
```

```fuga clean value=false
(all [false true])
```

Ein `:else` an diesen vieren ist eine Angabe, die der Operator nicht nimmt; ihren Code bringen die Signaturen (Z13), und das Modell hält an:

```fuga clean open=signatures
(sum [1 2] :else 0)
```

## Modell

Was `sum` über eine leere Sammlung ergibt, steht in [[COLL-52]], was `count` ergibt, in [[COLL-18]].

```python
@form('any')
def eval_any(node, env, run):
    return any([truth(v, f'any in Zeile {node.line}') for v in aggregated(node, env, run)[0]])


@form('all')
def eval_all(node, env, run):
    return all([truth(v, f'all in Zeile {node.line}') for v in aggregated(node, env, run)[0]])
```
