---
type: rule
id: FAIL-12
title: "`prev` nach einem Tick ohne Wert"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`eval_prev` in [[PREV-02]] liest die Zelle, und die hält nach [[FAIL-07]] den letzten Wert"
---
# FAIL-12 `prev` nach einem Tick ohne Wert

> Hatte `e` bei der vorigen Aktivierung keinen Wert, ist `(prev e start)` der letzte Wert, den `e` seit dem Anfang oder dem letzten Reset hatte, und ohne einen solchen `start`.

Satz W2 ([[ADR-0125]]). Er sagt, was [[PREV-01]] offen lässt: „bei der vorigen Aktivierung“ gab es keinen Wert. In Tick 4 zeigt `prev` die Zwei von Tick 2:

```fuga finding=W-HINWEIS-30@2 value=0,1,2,2,4,5
(let [t (+ (prev t 0) 1)
      x (if (= t 3) (raise "x") t)]
  (prev x 0))
```

Gab es noch nie einen Wert, bleibt der Startwert:

```fuga finding=W-HINWEIS-30@2 value=7,7,7,3,4,5
(let [t (+ (prev t 0) 1)
      x (if (< t 3) (raise "x") t)]
  (prev x 7))
```

Ein Wert, den die Zelle nicht annimmt, weil er nicht endlich ist ([[FINITE-05]]), zählt dabei wie keiner. `x` ist 1.0 und NaN, hat in Tick 3 keinen Wert und ist danach 4.0:

```fuga finding=W-HINWEIS-30@2 value=0.0,1.0,1.0,1.0,4.0
(let [t (+ (prev t 0) 1)
      x (if (= t 3) (raise "x") (if (= t 2) (/ 0.0 0.0) (float t)))]
  (prev x 0.0))
```
