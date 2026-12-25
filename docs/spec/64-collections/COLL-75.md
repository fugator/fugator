---
type: rule
id: COLL-75
title: "filter über Events gibt Events"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`eval_filter` in [[COLL-33]]; den Typ gibt `same_collection` in [[64-collections]]"
---
# COLL-75 `filter` über Events gibt Events

> `filter` über Events gibt Events, jedes an der Position seines Elements in der Tick-Ordnung.

Satz N8 ([[ADR-0150]]), zu Karte 1. `filter` gibt die Art seiner Sammlung weiter wie ein `for-each` ([[EACH-03]]), auch über einer `Seq` und einem Pool ([[COLL-09]], [[COLL-36]]):

```fuga clean value=[],[5]
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e) (send 3 -> e))
(filter (port a e) (fn [x] (> x 4)))
```

An der Position hängt, wo ein Event nach einem `merge` steht ([[EACH-33]]). Die 5 kam vor der 3, die 3 vor der 4:

```fuga clean value=[],[5|3|4]
(defisland a :tick 60 :out [(e (Events Int)) (f (Events Int))]
  (send 5 -> e)
  (send 3 -> f)
  (send 4 -> e))
(let [xs (filter (port a e) (fn [x] true))]
  (merge xs (port a f)))
```

```fuga clean value=[],[3|4]
(defisland a :tick 60 :out [(e (Events Int)) (f (Events Int))]
  (send 5 -> e)
  (send 3 -> f)
  (send 4 -> e))
(let [xs (filter (port a e) (fn [x] (< x 5)))]
  (merge xs (port a f)))
```

Es sind Events, also trägt kein `prev` sie in den nächsten Tick ([[PREV-13]]), und ein `every-when` liest sie nicht ([[EVERY-11]]):

```fuga finding=E-ZUSTAND-01@3
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e))
(let [xs (filter (port a e) (fn [x] (> x 4)))]
  (prev xs (list Int)))
```

```fuga finding=E-TAKT-01@3
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e))
(let [xs (filter (port a e) (fn [x] (> x 4)))]
  (every-when true (count xs)))
```
