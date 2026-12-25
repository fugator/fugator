---
type: rule
id: SWAP-50
title: "Eine Bindung vor einem Aufruf"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`stands_for` ([[69-swap]])"
---
# SWAP-50 Eine Bindung vor einem Aufruf

> Nennt ein Name ohne Nummer eine Bindung und einen Aufruf, meint er die Bindung.

Satz 8 ([[ADR-0144]]). Eine Bindung heißt hier wie ein Operator, der daneben aufgerufen wird. `[main zaehler]` ist die Bindung und `[main (zaehler 1)]` der Aufruf ([[SWAP-40]]):

```fuga clean value=11,22,123,224
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(+ (zaehler 1)
   (let [zaehler (+ (prev zaehler 0) 10)] zaehler))
;; === swap 2
(Moved [main zaehler] [main zehner])
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(+ (zaehler 1)
   (let [zehner (+ (prev zehner 0) 100)] zehner))
```

Umgekehrt bekommt der Aufruf einen Namen:

```fuga clean value=11,22,132,242
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(+ (zaehler 1)
   (let [zaehler (+ (prev zaehler 0) 10)] zaehler))
;; === swap 2
(Moved [main (zaehler 1)] [main eins])
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(+ (let [eins (zaehler 100)] eins)
   (let [zaehler (+ (prev zaehler 0) 10)] zaehler))
```
