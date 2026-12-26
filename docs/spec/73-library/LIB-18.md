---
type: rule
id: LIB-18
title: "Der Betrag einer `Float`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-18 Der Betrag einer `Float`

> Der Betrag einer `Float` ist sie ohne Vorzeichen.

Satz N18 zu P6 ([[ADR-0088]]), auch bei -0.0.

```fuga clean value=2.5
(abs -2.5)
```

```fuga clean value=0.0
(abs -0.0)
```

```fuga finding=E-TYP-09@1
(abs true)
```

Der Betrag hat den Typ seines Arguments:

```fuga finding=E-TYP-09@1
(not (abs 1))
```

## Modell

```python
@typer('abs')
def type_abs(node, t):
    def wants(a):
        return a if t.expect(t.var(node.line, number=True), a, node.items[1], 'abs') else ANY
    return type_one('abs', node, t, wants)


@form('abs')
def eval_abs(node, env, run):
    return one_number('abs', node, env, run)


SCALAR['abs'] = lambda x: magnitude_int(x) if is_int(x) else float_result(abs(x))
```
