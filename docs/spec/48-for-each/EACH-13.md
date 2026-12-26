---
type: rule
id: EACH-13
title: "Ein Name im Körper hat das Element als Kontext"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# EACH-13 Ein Name im Körper hat das Element als Kontext

> Ein Name im Körper hat das Element als Kontext: Ein `prev` im Körper gehört zum Element, auch auf den Binder, `(prev s start)` ist, was dasselbe Element im vorigen Lauf war; ein Name außerhalb ist für alle Elemente derselbe.

Der erste Satz von Z6 ([[ADR-0052]]), aus kern 4.1 Nr. 2: „Name im Körper eines `for-each`, die Element-Instanz“. Ein `prev` auf den Binder liefert, was das Element im vorigen Lauf war:

```fuga clean value=[0|0|0],[1|2|3]
(for-each [x [1 2 3]] (prev x 0))
```

Das gilt auch, wenn das `prev` im vorigen Lauf nicht gerechnet hat: Hier rechnet `(prev x 5)` erst ab Tick 1 und liefert dort 0, was das Element in Tick 0 war:

```fuga clean value=[0],[0],[10],[20]
(let [t (+ (prev t -1) 1)]
  (for-each [x [(* t 10)]]
    (if (< t 1) 0 (prev x 5))))
```

Mit einem Schlüssel ist es dasselbe Element, auch wenn es an anderer Stelle steht. Hier tauschen die beiden Elemente in Tick 2 die Plätze, und `(prev i 9)` liefert den Index, den dasselbe Element im vorigen Lauf hatte:

```fuga clean value=[9|9],[1|0],[0|1]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5 7] [7 5]) :key x :index i]
    (prev i 9)))
```

Ein Name von außerhalb ist für alle Elemente derselbe:

```fuga clean value=[1|1],[2|2],[3|3]
(let [a (+ (prev a 0) 1)]
  (for-each [x [1 2]] a))
```

Eine Zahl, die nicht endlich ist, nimmt nur die Zelle ihres Elements nicht an ([[FINITE-05]]); die andere läuft weiter:

```fuga clean value=[0.0|0.0],[1.0|2.0],[1.0|4.0],[3.0|6.0]
(let [t (+ (prev t 0) 1)]
  (for-each [i [1 2]]
    (let [x (if (and (= t 2) (= i 1)) (/ 0.0 0.0) (float (* i t)))] (prev x 0.0))))
```

## Modell

Jeder Binder ist für sein Element eine Zelle am Ort des Elements: Sie hält, was er in diesem Lauf bindet, und ein `prev` auf ihn liest, was sie vom vorigen Lauf hält. Ein Swap übernimmt sie nur, wenn ein `prev` den Binder liest ([[SWAP-12]]). Der Index ist die Position in der ersten Sammlung ([[EACH-08]], [[EACH-09]]). Den Ausdruck hinter `:key` rechnet der Prüfer mit denselben Namen, aber ohne Ort ([[EACH-26]]).

```python
def bound(node, row, env, place, run):
    """The names of one element: each binder its element, the index its position in the first collection."""
    pairs, options, body = each_parts(node)
    inner = Env(dict(env.values), dict(env.places))
    for n, v in zip(binders(pairs, options), [v for i, v in row] + [row[0][0]]):
        if not is_blank(n):                              # _ binds nothing (LET-15)
            if place is not None:
                inner.places[n.text] = place
                v = kept_in((place, n.text), v, run)
            inner.values[n.text] = v
    return inner
```
