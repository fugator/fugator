---
type: rule
id: COLL-41
title: "iterate-until ohne Ende ergibt die Stufe nach :max Schritten"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_iterate_until` in [[COLL-40]]"
---
# COLL-41 `iterate-until` ohne Ende ergibt die Stufe nach `:max` Schritten

> Ist `iterate-until` nach `:max` Schritten nicht fertig, ist sein Wert die Stufe nach `:max` Schritten.

N7 ([[ADR-0052]], Karte zu P1 Teil 1): ohne Warnung. Das Beispiel aus dem Dokument hatte die Bedingung `(> x 100)`; das Modell kennt `>` nicht, und `(< 100 x)` sagt dasselbe:

```fuga clean value=5
(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 100 x)) :max 5)
```

Mit `:max 0` ist der Startwert das Ergebnis:

```fuga clean value=0
(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 100 x)) :max 0)
```
