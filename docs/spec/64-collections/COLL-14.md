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

Ohne `:capacity`, mit `:capacity` aus einer Zahl, die keine ganze ist, mit `:overflow` anders als `:ring`, mit `:domain` anders als `:cpu` und `:gpu` und mit einem `:init`, das einen Wert eines anderen Typs gibt, sagen die Signaturen, was gilt, und das Modell hält an:

```fuga finding=E-AUFRUF-01@1
(count (pool Int :domain :cpu))
```

```fuga finding=E-TYP-09@1
(count (pool Int :capacity 2.5 :domain :cpu))
```

```fuga clean open=library
(count (pool Int :capacity 2 :domain :cpu :overflow :drop))
```

```fuga clean open=library
(count (pool Int :capacity 2 :domain :disk))
```

```fuga clean open=library
(count (pool Int :capacity 2 :domain 4))
```

```fuga finding=E-TYP-09@1
(count (pool Int :capacity 2 :domain :cpu :init (fn [i] 0.5)))
```

Ein Pool ohne `:domain :cpu` liegt auf der GPU ([[GPU-03]]) und rechnet dort wie auf der CPU ([[GPU-61]], [[GPU-62]]). Eine `:capacity` unter null zählt wie null ([[COLL-63]]).

## Modell

Mit `:init` sind die Plätze in ihrer Ordnung belegt; das ist die Ordnung des Belegens, nach der `:overflow :ring` ersetzt ([[COLL-26]]).

```python
@form('pool')
def eval_pool(node, env, run):
    options = call_parts(node)[1]
    size = evaluate(options[':capacity'], env, run)
    one_kind(f':capacity in Zeile {node.line}', [size], ('Int',))   # the checker sees to an Int, but not at a raster (box raster-signatures in 67-rasters)
    size = bound(size)
    ring = ':overflow' in options
    if ':init' not in options:
        return Pool((EMPTY,) * size, (), (), ring)
    init = evaluate(options[':init'], env, run)
    values = tuple(call(init, [i], run, node) for i in range(size))
    return Pool(values, tuple(range(size)), tuple(range(size)), ring)
```
