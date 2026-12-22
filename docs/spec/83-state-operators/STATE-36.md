---
type: rule
id: STATE-36
title: "`ease-in`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-36 `ease-in`

> `(ease-in x)` ist `(* x x)`.

Satz N44 zu P14 ([[ADR-0113]]): langsam los. Vorher wird x begrenzt ([[STATE-39]]).

```fuga clean value=0.0625
(ease-in 0.25)
```

```fuga clean value=[0.0|0.25|1.0]
[(ease-in 0.0) (ease-in 0.5) (ease-in 1.0)]
```

```fuga clean value=0.010000000707805157
(ease-in 0.1)
```

## Modell

```python
def eased(head, curve):
    """An operator of the library from a Float to a Float, a curve over 0 to 1 (STATE-39). Over a raster only the
    library knows it (as with mix, LIB-29)."""
    sig = Signature(head, [FLOAT], {}, FLOAT, {})
    library_calls(head)

    @typer(head)
    def type_ease(node, t):
        result = call_with(sig, node, t)
        for x in node.items[1:2]:
            typ = t.types[x.path]
            t.known(typ, lambda: is_raster(seen(typ, t)) and leave_open(t.facts, 'library', f'{head} über einem Raster in Zeile {node.line}'))
        return result

    @form(head)
    def eval_ease(node, env, run):
        return curve(clamped(evaluate(node.items[1], env, run)))


def times(a, b):
    return apply_operator('*', [a, b])


def minus(a, b):
    return apply_operator('-', [a, b])


eased('ease-in', lambda x: times(x, x))
```
