---
type: rule
id: COLL-14
title: "Ohne :init ist ein Pool leer"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-14 Ohne `:init` ist ein Pool leer

> Ohne `:init` ist ein Pool leer; mit `:init` ist jeder Platz belegt, Platz i mit dem Wert des Delegates für i.

Der sechste Satz von Z9 ([[ADR-0052]]). `:capacity` ist die Zahl der Plätze:

```fuga clean value=<_|_|_>
(pool Int :capacity 3 :domain :cpu)
```

```fuga clean value=<0|10|20>
(pool Int :capacity 3 :domain :cpu :init (fn [i] (* i 10)))
```

Ohne `:capacity`, mit `:capacity` aus einer Zahl, die keine ganze ist, mit `:overflow` anders als `:ring` und mit einem `:init`, das einen Wert eines anderen Typs gibt, sagen die Signaturen, was gilt, und das Modell hält an:

```fuga clean open=signatures
(count (pool Int :domain :cpu))
```

```fuga clean open=signatures
(count (pool Int :capacity 2.5 :domain :cpu))
```

```fuga clean open=signatures
(count (pool Int :capacity 2 :domain :cpu :overflow :drop))
```

```fuga clean open=signatures
(count (pool Int :capacity 2 :domain :cpu :init (fn [i] 0.5)))
```

Ein Pool ohne `:domain :cpu` liegt auf der GPU; den kennt das Modell nicht (Kasten `gpu-pools` in [[64-collections]]). Was bei `:capacity` unter null gilt, ist offen ([[NR-61]]).

## Modell

Mit `:init` sind die Plätze in ihrer Ordnung belegt; das ist die Ordnung des Belegens, nach der `:overflow :ring` ersetzt ([[COLL-26]]).

```python
@form('pool')
def eval_pool(node, env, run):
    args, options = call_parts(node)
    kind = KINDS[args[0].text]
    size = evaluate(options[':capacity'], env, run)
    if not is_int(size):
        not_modelled('signatures', f'Pool mit :capacity {show_value(size)} in Zeile {node.line}')
    if size < 0:
        open_question('NR-61', f'Pool mit :capacity {size} in Zeile {node.line}')
    ring = ':overflow' in options
    if ':init' not in options:
        return pool_of(kind)((EMPTY,) * size, (0,) * size, (), ring)
    init = evaluate(options[':init'], env, run)
    values = tuple(call(init, [i], run, node) for i in range(size))
    if any(type(v) is not kind for v in values):
        not_modelled('signatures', f':init des Pools in Zeile {node.line} gibt einen Wert anderer Art')
    return pool_of(kind)(values, (1,) * size, tuple(range(size)), ring)
```
