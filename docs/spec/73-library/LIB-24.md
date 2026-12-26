---
type: rule
id: LIB-24
title: "Ganze Zahlen aus einer `Float`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-24 Ganze Zahlen aus einer `Float`

> `floor-int`, `ceil-int`, `round-int` und `int` geben zu einer `Float` einen `Int`: abgerundet, aufgerundet, zur nächsten und zur Null hin.

Satz N24, die Antwort A auf Karte 2 ([[ADR-0088]]).

```fuga clean value=2
(floor-int 2.7)
```

```fuga clean value=-2
(ceil-int -2.7)
```

```fuga clean value=3
(round-int 2.7)
```

```fuga clean value=-2
(int -2.7)
```

```fuga finding=E-TYP-09@1
(int true)
```

Sie geben einen `Int`:

```fuga finding=E-TYP-09@1
(not (floor-int 1.5))
```

Der Typ des Ergebnisses steht fest, auch wo noch nichts den des Arguments nennt, hier in einem `fn`, den niemand benutzt:

```fuga finding=E-TYP-09@1
(let [f (fn [x] (+ (int x) 1.5))]
  1)
```

Und ein Aufruf legt sein Argument fest, wo sonst nichts es festlegt; `x` ist eine `Float`:

```fuga clean value=1
(let [f (fn [x] (int x))
      g (fn [h] 1)]
  (g f))
```

## Modell

```python
@typer('floor-int', 'ceil-int', 'round-int', 'int')
def type_to_int(node, t):
    head = node.items[0].text
    def wants(a):
        float_in(a, t, node, head)
        return INT
    return type_one(head, node, t, wants)


@form('floor-int')
@form('ceil-int')
@form('round-int')
@form('int')
def eval_to_int(node, env, run):
    head = node.items[0].text
    (x,) = library_values(node, env, run)
    return into_int(int_of(TO_INT[head], x))


TO_INT = {'floor-int': math.floor, 'ceil-int': math.ceil, 'round-int': nearest_int, 'int': math.trunc}
```
