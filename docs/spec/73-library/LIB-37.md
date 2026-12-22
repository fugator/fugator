---
type: rule
id: LIB-37
title: "`length`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-37 `length`

> `(length v)` ist `(sqrt (dot v v))`.

Satz N37 zu P12 ([[ADR-0088]]).

```fuga clean value=5.0
(length (vec2 3.0 4.0))
```

`dot` gibt über einem `IVec2` eine `Int`, und `sqrt` nimmt eine `Float` ([[LIB-20]]):

```fuga finding=E-TYP-09@1
(length (ivec2 3 4))
```

## Modell

```python
@typer('length')
def type_length(node, t):
    float_vector('length', node, t, 1)
    return FLOAT


def length(v):
    return square_root(dot(v, v))


@form('length')
def eval_length(node, env, run):
    return length(*library_values('length', node, env, run))
```
