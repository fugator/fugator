---
type: rule
id: FINITE-24
title: "`fit-curve` und ein Punkt ohne endliche Lage"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`distinct` in [[DRAW-74]]"
---
# FINITE-24 `fit-curve` und ein Punkt ohne endliche Lage

> Ein Eckpunkt, dessen Lage nicht endlich ist, zählt für `fit-curve` nicht.

Satz N49 zu P10 ([[ADR-0162]]), wie ein Punkt mit derselben Lage wie sein Vorgänger ([[DRAW-74]]); so verdirbt er nicht den ganzen Strich:

```pycon
>>> fit = lambda xs: show_value(run_ticks(read(f'(fit-curve [{xs}] :tolerance 0.1)'), 1, ())[0][0])
>>> glatt = fit('(vec2 0.0 0.0) (vec2 1.0 0.0)')
>>> [fit(xs) == glatt for xs in ('(vec2 0.0 0.0) (vec2 (/ 0.0 0.0) 0.0) (vec2 1.0 0.0)', '(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.5 (/ 1.0 0.0))')]
[True, True]
```

Der Vorgänger eines Punkts ist dann der letzte, der zählt:

```pycon
>>> fit = lambda xs: show_value(run_ticks(read(f'(fit-curve [{xs}] :tolerance 0.1)'), 1, ())[0][0])
>>> fit('(vec2 0.0 0.0) (vec2 (/ 0.0 0.0) 0.0) (vec2 0.0 0.0) (vec2 1.0 0.0)') == fit('(vec2 0.0 0.0) (vec2 1.0 0.0)')
True
```
