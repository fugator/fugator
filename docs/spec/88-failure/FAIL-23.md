---
type: rule
id: FAIL-23
title: "`try` mit `:hold`"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`attempted` in [[FAIL-22]] schreibt beide"
---
# FAIL-23 `try` mit `:hold`

> `(try e :hold start)` steht für `(let [h (match (catch e) ((Ok v) v) ((Err _) (prev h start)))] h)`, mit einem Namen für `h`, der im Programm nicht vorkommt.

Satz S8c zu P8 ([[ADR-0125]]). `ne-abschluss.md` 5.2a: „Der Wert ist `e`, sonst der letzte Wert, den `e` hatte, anfangs `start`.“

```fuga clean value=1,2,2,4,5
(let [t (+ (prev t 0) 1)]
  (try (if (= t 3) (raise "x") t) :hold 0))
```

```fuga clean value=7,2,3,4,5
(let [t (+ (prev t 0) 1)]
  (try (if (= t 1) (raise "x") t) :hold 7))
```

Weil `:hold` eine Zelle ist, darf es nicht in einem `fn` und nicht in einem Startwert stehen, wie ein `prev` ([[FN-02]], [[PREV-06]]):

```fuga finding=E-REIN-01@1
(let [f (fn [x] (try (at! [1 2] x) :hold 0))] (f 1))
```

```fuga finding=E-REIN-05@1
(let [a (prev a (try (at! [1 2] 0) :hold 0))] a)
```

Zwei `try` mit `:hold` halten jedes für sich:

```fuga clean value=1,1,0
(let [t (+ (prev t 0) 1)]
  (- (try (if (= t 3) (raise "x") t) :hold 0)
     (try (if (= t 1) (raise "x") (- t 1)) :hold 0)))
```
