---
type: rule
id: GPU-03
title: "Ein Pool liegt auf der GPU, außer mit :domain :cpu"
status: decided
source: "W7 Regel 3"
decisions:
  - "[[ADR-0058]]"
---
# GPU-03 Ein Pool liegt auf der GPU, außer mit :domain :cpu

> Ein Pool liegt auf der GPU, außer er trägt `:domain :cpu`.

Der Satz aus W7 Regel 3, wörtlich ([[ADR-0058]], Z1.8). `(count ps)` liegt deshalb auf der GPU, und als Bedingung eines `if` ist es `E-LIFT-01` ([[GPU-30]]); mit `:domain :cpu` ergibt es 2:

```fuga finding=E-LIFT-01@2
(let [ps (pool Float :capacity 8)]
  (if (< 0 (count ps)) 1 2))
```

```fuga clean value=2
(let [ps (pool Float :capacity 8 :domain :cpu)]
  (if (< 0 (count ps)) 1 2))
```

Ein Pool auf der GPU hält seine Plätze wie einer auf der CPU ([[48-for-each]]):

```fuga clean value=gpu<0|1|_>
(append (pool Int :capacity 3) [0 1])
```

## Modell

```python
def on_the_gpu(original):
    """A pool without :domain :cpu is a pool on the GPU."""
    def evaluate_pool(node, env, run):
        pool = original(node, env, run)
        options = call_parts(node)[1]
        if ':domain' in options and text_of(options[':domain']) == ':cpu':
            return pool
        return pool_of(type(pool).kind, True)(pool.places, pool.fills, pool.filled, pool.ring)
    return evaluate_pool


FORMS['pool'] = on_the_gpu(FORMS['pool'])
```
