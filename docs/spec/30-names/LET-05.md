---
type: rule
id: LET-05
title: "Wert"
status: decided
decisions:
  - "[[ADR-0003]]"
source: "kern 2 Nr. 12 (K4)"
---
# LET-05 Wert

> Ein Körper ist eine Folge von Ausdrücken. Sein Wert ist der des letzten; alle davor sind Wirkungen und haben den Typ `Unit`.

```fuga clean value=6
(let [a 2
      b (* a 3)]
  b)
```

## Modell

```python
@form('let')
def eval_let(node, env, run):
    names, exprs, body = let_parts(node)
    inner = Env(dict(env.values), dict(env.places))
    for n in names:
        if not is_blank(n):                               # _ binds nothing (LET-09)
            inner.places[n.text] = node.path              # prev may look at any name of this let
    for n, e in zip(names, exprs):
        value = evaluate(e, inner, run)
        if not is_blank(n):
            inner.values[n.text] = value
            run.fresh[(node.path, n.text)] = value
    if len(body) > 1:
        not_modelled('effects', f'let in Zeile {node.line} mit {len(body)} Ausdrücken im Körper')
    return evaluate(body[0], inner, run)
```
