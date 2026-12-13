---
type: rule
id: COLL-39
title: "Was der Schritt-Delegate bekommt"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_iterate` in [[COLL-33]], `eval_iterate_until` in [[COLL-40]], `eval_iterate_all` in [[COLL-45]]"
---
# COLL-39 Was der Schritt-Delegate bekommt

> Der Schritt-Delegate von `iterate`, `iterate-until` und `iterate-all` bekommt den Wert und die Zahl der Schritte davor; die Bedingung von `iterate-until` bekommt nur den Wert.

N13 ([[ADR-0052]], Karte zu P2). Der erste Schritt bekommt 0. Das Beispiel aus dem Dokument rechnet 1 + 0 + 1 + 2:

```fuga clean value=4
(iterate 1 3 (fn [s i] (+ s i)))
```

```fuga clean value=[0|0|1|2]
(iterate-all 0 3 (fn [s i] i))
```

```fuga clean value=20
(iterate-until 0 (fn [x i] (+ x 10)) (fn [x] (< 15 x)) :max 5)
```
