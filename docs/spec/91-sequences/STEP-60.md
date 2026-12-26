---
type: rule
id: STEP-60
title: "Ein Name im Ablauf, dessen Wert nicht endlich ist"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`still_held` in [[STEP-22]]"
---
# STEP-60 Ein Name im Ablauf, dessen Wert nicht endlich ist

> Hält ein Ablauf einen Namen, dessen Wert oder ein Teil davon nie endlich war, gibt der Name vom nächsten Tick an dort den neutralen Wert seines Typs.

Satz N53 aus dem Bau ([[ADR-0162]]). Im Tick, in dem der Ablauf an der Bindung ankommt, gibt der Name, was gerechnet ist ([[STEP-22]], [[FINITE-17]]); danach gibt er, was seine Zelle hält ([[FINITE-14]]), denn einen Startwert hat er nicht:

```fuga clean value=inf,0.0,0.0
(let [t (+ (prev t 0) 1)]
  (sequence
    (let [x (/ 1.0 0.0)]
      (stay x))))
```

Was der Name behält, ist schon im selben Tick nicht mehr Unendlich, sondern nichts ([[ZS-32]]):

```pycon
>>> trees = read('(sequence (let [x (/ 1.0 0.0)] (stay x)))')
>>> tick(trees, {})[1][trees[0].items[1].path, 'x']
Unheld(neutral=0.0)
```

„Nie“ zählt ab der Bindung. Kommt der Ablauf in einer neuen Runde wieder an ihr an, beginnt der Name neu ([[STEP-18]]) und behält nicht, was er in der Runde davor hatte:

```fuga clean effects=1.0->p,1.0->q;2.0->p,2.0->q,0.0->q,0.0->q
(let [t (+ (prev t 0) 1)]
  (sequence
    (repeat
      (let [x (if (< t 3) (float t) (/ 0.0 0.0))]
        (send x -> p)
        (wait 0.0)
        (send x -> q)))))
```

Eine Liste behält, was an ihr endlich ist:

```fuga clean value=[2.0|NaN],[2.0|0.0],[2.0|0.0]
(let [t (+ (prev t 0) 1)]
  (sequence
    (let [xs [2.0 (/ 0.0 0.0)]]
      (stay xs))))
```

Auch wo ein Muster den Namen bindet:

```fuga clean value=inf,0.0,0.0
(sequence (match (Some (/ 1.0 0.0)) ((Some x) (stay x)) ((None) (stay 0.0))))
```
