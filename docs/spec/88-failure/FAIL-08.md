---
type: rule
id: FAIL-08
title: "Ein Port ohne neuen Wert"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "ein `send` ohne Wert ist keine Wirkung ([[EFFECT-12]]); der Port hält, was zuletzt an ihn ging ([[PORT-04]])"
---
# FAIL-08 Ein Port ohne neuen Wert

> Fehlt einem `send` sein Wert, behält ein Wert-Port seinen Wert, und ein Event-Port sendet nichts.

Satz S5h, aus Regel 6 in `ne-abschluss.md` 5.2b; dort steht der Satz nach dem über die Zellen, und was fehlt, ist der neue Wert. Der Port `n` behält in Tick 2 die Eins:

```fuga finding=W-HINWEIS-30@3 value=0,1,1,3,4
(defisland a :tick 60 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (if (= t 2) (raise "x") t) -> n)))
(port a n)
```

Ein Port für Events bekommt in Tick 2 keines; der Zähler steht dafür einmal still:

```fuga finding=W-HINWEIS-30@3 value=0,1,1,2,3
(defisland a :tick 60 :out [(e (Events Int))]
  (let [t (+ (prev t 0) 1)]
    (send (if (= t 2) (raise "x") t) -> e)))
(let [c (fold (prev c 0) (port a e) (fn [n _] (+ n 1)))] c)
```
