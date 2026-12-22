---
type: rule
id: MATH-29
title: "`step`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-29 `step`

> `(step e x)` ist 1.0, wenn `(<= e x)` gilt, und sonst 0.0, für zwei `Float`.

Satz N24 zu P9 und P18 ([[ADR-0107]]), in der Folge der Argumente von WGSL und GLSL: erst die Kante, dann der Wert.

```fuga clean value=1.0
(step 0.5 0.5)
```

```fuga clean value=0.0
(step 0.5 0.4)
```

```fuga clean value=1.0
(step 0 1)
```

```fuga finding=E-TYP-09@1
(step 0.5 (floor-int 1.5))
```

`step` ist die Kante, `fade` die Farbe ([[MATH-40]]), wie `korpus/neu/` sie schreibt (P18). Ein eigener Name verdeckt einen der Bibliothek, wo er gilt ([[DEFOP-13]]); 24-delegates nennt einen Parameter `step`:

```fuga clean value=1.0
(defop doppelt [(step Float)] -> Float (* step 2.0))
(doppelt 0.5)
```

## Modell

```python
TYPERS['step'] = lambda node, t: floats('step', node, t, 2)


def step_at(e, x):
    return 1.0 if COMPARED['<='](e, x) else 0.0


@form('step')
def eval_step(node, env, run):
    return step_at(*library_values('step', node, env, run))
```
