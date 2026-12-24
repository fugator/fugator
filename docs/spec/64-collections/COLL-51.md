---
type: rule
id: COLL-51
title: ":else wird in jedem Tick gerechnet"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-51 `:else` wird in jedem Tick gerechnet

> `:else` ist ein Argument und wird in jedem Tick gerechnet: Fehlt sein Wert, fehlt der des Aggregats, auch über eine Sammlung, die nicht leer ist; einen Fehler fängt es nicht.

Der dritte Satz von Z13 ([[ADR-0052]]). Hier zählt ein Zähler in `:else` in jedem Tick, auch in den beiden, in denen die Sammlung nicht leer ist; im dritten und vierten Tick ist sie leer, und sein Wert gilt:

```fuga clean value=10,10,3,4
(let [t (+ (prev t -1) 1)]
  (mean (if (< t 2) [10] (list Int))
        :else (let [n (+ (prev n 0) 1)] n)))
```

Hat `:else` keinen Wert, hat das Aggregat keinen, auch über `[1 2]`. Einen Fehler in der Sammlung fängt es nicht ([[COLL-46]]):

```fuga clean value=_
(mean [1 2] :else (raise "leer"))
```

```fuga clean value=_
(mean (if true (raise "leer") [1 2]) :else 0)
```

## Modell

```python
def aggregated(node, env, run):
    """The elements of the collection of an aggregate and the value of :else, computed in every tick."""
    xs = evaluate(call_parts(node)[0][0], env, run)
    options = call_parts(node)[1]
    otherwise = evaluate(options[':else'], env, run) if ':else' in options else None
    return elements(xs, node), otherwise
```
