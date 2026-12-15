---
type: rule
id: COLL-05
title: "[a b c] ist eine Liste"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-05 `[a b c]` ist eine Liste

> In einem Ausdruck ist `[a b c]` die Liste `(list a b c)`.

N22 ([[ADR-0052]], P9). Angaben von Deklarationen und Definitionen regelt der Satz nicht, nur Ausdrücke:

```fuga clean value=3
(count [1 2 3])
```

```fuga clean value=[1|2|3]
[1 2 3]
```

```fuga clean value=[1|2|3]
(list 1 2 3)
```

Die Elemente sind Ausdrücke wie die Argumente von `list`; ein `prev` über einem Ausdruck ohne Namen bekommt auch dort den Hinweis aus [[PREV-05]]:

```fuga finding=W-ZUSTAND-03@1 value=[0],[3]
[(prev (+ 1 2) 0)]
```

Eine leere Liste trägt ihren Typ: `(list Int)` ist eine leere Liste aus `Int`, wie im Startwert von [[PREV-08]]:

```fuga clean value=0
(count (list Int))
```

Ohne Typ bekommt eine leere Liste ihren Typ aus dem Gebrauch, wie jeder Ausdruck (P9 im Dokument des Pakets, nach [[ADR-0036]] F1). Im Startwert eines `prev` reicht das nicht: Dort verlangt [[PREV-08]] den Typ, und das ist `E-TYP-01`:

```fuga finding=E-TYP-01@1
(let [xs (prev xs [])]
  xs)
```

Legt auch der Gebrauch den Typ nicht fest, ist das `E-TYP-01` ([[TYPE-13]], die Antwort auf [[NR-39]]):

```fuga finding=E-TYP-01@1
(count [])
```

Eine Liste aus einem Zahlliteral ohne Punkt und einem `Float` ist eine Liste aus `Float` ([[NUM-08]]):

```fuga clean value=2
(count [1 2.0])
```

## Modell

`[a b c]` und `(list a b c)` rechnen dasselbe. Wo eine leere Liste keinen Typ trägt und auch ihr Gebrauch keinen festlegt, ist das `E-TYP-01` ([[TYPE-13]]); in `(append [] [1])` legt ihn das zweite Argument fest.

```python
def make_list(args, env, run):
    """(list a b c) and [a b c]: the values in their order; (list Int) is an empty list of Int."""
    if len(args) == 1 and written(args[0].path) not in run.types:
        return Items()                                   # a type, not a value: the checker typed no expression there
    return Items(no_events(evaluate(a, env, run), 'eine Liste') for a in args)


@form('list')
def eval_list(node, env, run):
    return make_list(call_parts(node)[0], env, run)


def eval_vector(node, env, run):
    return make_list(node.items, env, run)


BRACKETS['['] = (scan_vector, eval_vector)

```
