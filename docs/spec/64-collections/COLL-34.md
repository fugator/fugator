---
type: rule
id: COLL-34
title: "fold beginnt mit dem Startwert"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-34 `fold` beginnt mit dem Startwert

> `(fold start xs f)` ruft `f` mit dem Wert bisher und jedem Element von `xs` in dessen Reihenfolge, beginnend mit `start`.

N23 ([[ADR-0052]], Karte zu P10). Das Beispiel aus dem Dokument, gerechnet als `(- (- 10 1) 2)`:

```fuga clean value=7
(fold 10 (list 1 2) (fn [a x] (- a x)))
```

Über eine leere Sammlung ist das Ergebnis der Startwert:

```fuga clean value=10
(fold 10 (list Int) (fn [a x] (- a x)))
```

Steht an der Stelle des Delegates keine Funktion, sagen die Typen, was gilt, und das Modell hält an:

```fuga clean open=signatures
(fold 0 [1 2] 5)
```

## Modell

```python
def folded(start, xs, step):
    """fold: step with the value so far and each element in its order, beginning with start."""
    value = start
    for x in xs:
        value = step(value, x)
    return value


@form('fold')
def eval_fold(node, env, run):
    start, xs, f = [evaluate(a, env, run) for a in call_parts(node)[0]]
    return folded(start, elements(xs, node), lambda a, x: call(f, [a, x], run, node))
```
