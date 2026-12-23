---
type: rule
id: LIB-45
title: "`or-else`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-45 `or-else`

> `(or-else o x)` ist der Wert in `o`, wenn `o` ein `Some` ist, und sonst `x`.

Satz N45 zu P14 ([[ADR-0088]]). `x` wird als Argument immer gerechnet (kern 1.1); `or-else` über `Result` gehört zum Paket Fehler.

```fuga clean value=3
(or-else (Some 3) 0)
```

```fuga clean value=0
(or-else (None) 0)
```

Die 1 wird `Float`, weil der Ausdruck seine Typen gemeinsam bestimmt ([[TYPE-01]], [[NUM-08]]):

```fuga clean value=1.0
(or-else (Some 1) 0.5)
```

```fuga finding=E-TYP-09@1
(or-else (Some 1) true)
```

## Modell

```python
OR_ELSE = Signature('or-else', [option(Con('t')), Con('t')], {}, Con('t'), {'t': Con('t')})
library_calls('or-else')


@typer('or-else')
def type_or_else(node, t):
    return call_with(OR_ELSE, node, t)


@form('or-else')
def eval_or_else(node, env, run):
    o, x = [evaluate(a, env, run) for a in node.items[1:]]
    if not isinstance(o, Case):      # a raster or a value on the GPU, whose type the checker does not know
        not_modelled('raster-signatures', f'or-else über {show_value(o)} in Zeile {node.line}')
    return o.payload[0] if o.name == 'Some' else x
```
