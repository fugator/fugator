---
type: rule
id: COLL-28
title: "Die eingebauten Operatoren mit Delegate"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
implementation: "`eval_filter` und `eval_iterate` in [[COLL-33]], `eval_fold` in [[COLL-34]], `eval_iterate_until` in [[COLL-40]], `eval_iterate_all` in [[COLL-45]]"
---
# COLL-28 Die eingebauten Operatoren mit Delegate

> Zu den eingebauten Operatoren mit Delegate gehören `filter`, `fold`, `iterate` (mit Index), `iterate-until` (erst prüfen, `:max` ist Pflicht) und `iterate-all` (alle Stufen samt Startwert).

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`filter`, `fold`, `iterate` (mit Index), `iterate-until` (erst prüfen, `:max` ist Pflicht), `iterate-all` (alle Stufen samt Startwert).“, mit der Quelle kern 5.3 Nr. 1 (E2, E10, F10). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der erste Satz von kern 5.3 Nr. 1, wörtlich ([[ADR-0052]], Z15): die fünf eingebauten Operatoren mit Delegate. Was jeder rechnet, sagen die Regeln danach; hier je einer:

```fuga clean value=[3|4]
(filter [1 2 3 4] (fn [x] (< 2 x)))
```

```fuga clean value=6
(fold 0 [1 2 3] (fn [a x] (+ a x)))
```

`iterate` gibt dem Delegate den Index des Schritts ([[COLL-39]]):

```fuga clean value=3
(iterate 0 3 (fn [s i] (+ s i)))
```

`iterate-until` prüft erst ([[COLL-40]]); `:max` ist Pflicht ([[COLL-42]]):

```fuga clean value=16
(iterate-until 1 (fn [x i] (* x 2)) (fn [x] (< 10 x)) :max 8)
```

`iterate-all` gibt alle Stufen samt Startwert ([[COLL-45]]):

```fuga clean value=[1|2|4|8]
(iterate-all 1 3 (fn [s i] (* s 2)))
```
