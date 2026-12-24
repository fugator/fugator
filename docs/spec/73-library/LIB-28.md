---
type: rule
id: LIB-28
title: "`float`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-28 `float`

> `(float n)` ist der `Int` `n` als `Float`, gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle.

Satz N28 zu P9 ([[ADR-0088]]).

```fuga clean value=3.0
(float 3)
```

```fuga clean value=16777216.0
(float 16777217)
```

```fuga clean value=0.09999999403953552
(* 0.02 (float 5))
```

Ohne `float` bleibt ein `Int` einer ([[NUM-05]]):

```fuga finding=E-TYP-09@1
(defop f [(i Int)] -> Float (* 0.02 i))
(f 5)
```

```fuga clean value=3.0
(float 3)
```

Die Null hat kein Vorzeichen:

```fuga clean value=0.0
(float 0)
```

`float` gibt eine `Float`:

```fuga finding=E-TYP-09@1
(not (float 1))
```

Das gilt auch, wo noch nichts den Typ des Arguments nennt. `a` steht hier neben einer `Float` und ist damit selbst eine ([[TYPE-02]]):

```fuga clean value=1.0
(let [a 1
      f (fn [x] (+ (float x) a))]
  a)
```

## Modell

```python
@typer('float')
def type_float(node, t):
    def wants(a):
        t.expect(INT, a, node.items[1], 'float')
        return FLOAT
    return type_one('float', node, t, wants)


@form('float')
def eval_float(node, env, run):
    (n,) = library_values(node, env, run)
    return rounded(abs(n), 1, n < 0, f'float mit {n}')
```
