---
type: rule
id: STATE-42
title: "Eine Zeit, die NaN ist"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`step_smooth` in [[STATE-24]] fragt nach t > 0.0, `at_least` in [[STATE-28]] und `eval_retain` in [[FADE-43]] rechnen mit `time_over`"
---
# STATE-42 Eine Zeit, die NaN ist

> Ist die Zeit in Sekunden an `smooth`, `debounce` oder `retain` NaN, gilt 0.0.

Satz N42 zu P7 ([[ADR-0162]]), wie [[NATIVE-11]] für `delay`. Mit 0.0 geben alle drei, was hineingeht:

```fuga clean value=1.0,2.0,3.0
(let [t (+ (prev t 0) 1)]
  (smooth (float t) (/ 0.0 0.0)))
```

```fuga clean value=1.0,2.0,3.0
(let [t (+ (prev t 0) 1)]
  (debounce (float t) (/ 0.0 0.0)))
```

```fuga clean value=[1|2],[1]
(let [t (+ (prev t 0) 1)]
  (for-each [r (retain (if (< t 2) [1 2] [1]) :key (fn [x] x) :for (/ 0.0 0.0))] r.value))
```

Eine unendliche Zeit ist dagegen nie um ([[STATE-24]], [[STATE-28]], [[FADE-43]]):

```fuga clean value=1.0,1.0,1.0
(let [t (+ (prev t 0) 1)]
  (smooth (float t) (/ 1.0 0.0)))
```

```fuga clean value=1.0,1.0,1.0
(let [t (+ (prev t 0) 1)]
  (debounce (float t) (/ 1.0 0.0)))
```

```fuga clean value=[1|2],[1|2],[1|2]
(let [t (+ (prev t 0) 1)]
  (for-each [r (retain (if (< t 2) [1 2] [1]) :key (fn [x] x) :for (/ 1.0 0.0))] r.value))
```
