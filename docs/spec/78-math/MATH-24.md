---
type: rule
id: MATH-24
title: "`limit-length`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-24 `limit-length`

> `(limit-length v m)` ist für einen `Vec2` oder `Vec3` `v` gleich `v`, wenn `(length v)` nicht größer als `m` ist, und sonst `(* (normalize v) m)`.

Satz N19 zu W2 und P7 ([[ADR-0107]]). Wie `length` und `normalize` ([[LIB-37]], [[LIB-39]]) geht der eine Name über `Vec2` und `Vec3` durch die Tabelle der Bibliothek; ein Programm kann sie nicht erweitern (W2). 26-schwarm begrenzt so die Geschwindigkeit auf 0.4.

```fuga clean value=[1.5|2.0]
(let [v (limit-length (vec2 3.0 4.0) 2.5)] [v.x v.y])
```

```fuga clean value=[0.0|1.5|2.0]
(let [v (limit-length (vec3 0.0 3.0 4.0) 2.5)] [v.x v.y v.z])
```

Ist die Länge nicht größer, bleibt der Vektor, wie er ist, auch der Nullvektor; dort teilt nichts durch 0:

```fuga clean value=[3.0|4.0]
(let [v (limit-length (vec2 3.0 4.0) 5.0)] [v.x v.y])
```

```fuga clean value=[0.0|0.0]
(let [v (limit-length (vec2 0.0 0.0) 0.0)] [v.x v.y])
```

```fuga clean value=true
(= (limit-length (vec2 0.3 0.4) 1.0) (vec2 0.3 0.4))
```

```fuga finding=E-TYP-09@1
(limit-length (ivec2 3 4) 2.5)
```

```fuga finding=E-TYP-09@1
(limit-length 3.0 2.5)
```

```fuga finding=E-TYP-09@1
(limit-length (vec2 3.0 4.0) (floor-int 2.5))
```

```fuga finding=E-AUFRUF-01@1
(limit-length (vec2 3.0 4.0) 1.0 2.0)
```

Bis der Prüfer weiß, welcher Vektor es ist, wartet er ([[FN-08]]):

```fuga clean value=1
(let [f (fn [v] (limit-length v 1.0))]
  1)
```

Erst der Aufruf sagt, dass `v` keiner ist; falsch ist dann sein Argument ([[TYPE-32]]):

```fuga finding=E-TYP-09@2
(let [f (fn [v] (limit-length v 1.0))]
  (f 3.0))
```

## Modell

```python
@typer('limit-length')
def type_limit_length(node, t):
    def typed(args):
        v, m = args
        t.expect(FLOAT, m, argument(node, 1), 'limit-length')
        return waiting_type(node, t, [v], lambda: vector_type('limit-length', [v], node, t))
    return library_typed('limit-length', node, t, 2, 2, typed)


@form('limit-length')
def eval_limit_length(node, env, run):
    v, m = library_values('limit-length', node, env, run)
    if type_seen(v) not in ('Vec2', 'Vec3'):             # such as p.px, whose type the checker does not know
        not_modelled('raster-signatures', f'limit-length mit {show_value(v)} in Zeile {node.line}')
    m, n = not_below_zero(a_number(m, 'limit-length', node)), length(v)
    if not n > m:
        return v
    return like(v, [f_times(f_over(c, n), m) for c in components(v)])
```
