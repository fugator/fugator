---
type: rule
id: STATE-51
title: "`time-scaled` hat Zustand"
status: proposed
decisions:
  - "[[ADR-0180]]"
implementation: "`state_operator` in [[83-state-operators]]"
---
# STATE-51 `time-scaled` hat Zustand

> `time-scaled` hat Zustand und liegt in `core`.

Satz N4 zu Karte 1 ([[ADR-0180]], ohne eigene Karte), wie `time-true` ([[STATE-01]], [[STATE-02]]). Es steht in keinem `fn` ([[FN-02]]) und nicht unter `:pure` ([[PURE-19]]):

```fuga finding=E-REIN-01@1
(let [f (fn [x] (seconds (time-scaled x)))] (f 1.0))
```

```fuga finding=E-REIN-06@2
(defop f [(x Float)] -> Float :pure
  (seconds (time-scaled x)))
(f 1.0)
```

Jedes Element eines `for-each` hat seine eigene ([[EACH-12]]):

```fuga clean value=[0.0|0.0],[0.01666666753590107|0.03333333507180214]
(for-each [x [1.0 2.0]] (seconds (time-scaled x)))
```

Auf der GPU hält sie niemand ([[STATE-40]]); wer je Teilchen ein Tempo braucht, zählt es in einem `Float`:

```fuga finding=E-TYP-09@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (seconds (time-scaled p))))
```

```fuga clean value=0.0,0.01666666753590107
(use core :as c)
(seconds (c/time-scaled 1.0))
```

```fuga finding=E-NAME-07@2
(use time :as t)
(seconds (t/time-scaled 1.0))
```

Über einem Raster ist es ein Fehler, denn das Tempo ist eine Zahl:

```fuga finding=E-TYP-09@1 size=2x1
(time-scaled (generate (rel 1.0) (fn [p] 1.0)))
```

## Modell

```python
LIBRARY_MODULES['core'].add('time-scaled')
```
