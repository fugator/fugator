---
type: rule
id: SWAP-43
title: "Ein umbenannter defop"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`instances` ([[SWAP-04]]) vergleicht die Aufrufe mit dem Namen, den `Hints.same` gibt"
---
# SWAP-43 Ein umbenannter defop

> Nennen beide Stellen nur einen `defop`, ist der eine der andere: Der Swap ordnet ihre Aufrufe zu, als hießen sie gleich.

Satz 12 ([[ADR-0144]]). Ein Aufruf, der an keiner Bindung steht, findet seinen in der neuen Fassung am Namen des Operators ([[SWAP-04]]). Heißt der `defop` anders, verlöre jeder seinen Zustand; hier behalten ihn beide:

```fuga clean value=11,22,132,242
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(+ (zaehler 1) (zaehler 10))
;; === swap 2
(Moved [zaehler] [summe])
(defop summe [(schritt Int)] -> Int
  (let [n (+ (prev n 0) (* 10 schritt))] n))
(+ (summe 1) (summe 10))
```

Ohne ihn wird der Swap abgelehnt:

```fuga clean value=11,22,33,44
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(+ (zaehler 1) (zaehler 10))
;; === swap 2
(defop summe [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt 100)] n))
(+ (summe 1) (summe 10))
```

Heißt der neue wie einer, den es vorher auch gab, ist er trotzdem nur der genannte. `glow` war `glow2`; der alte `glow` ist weg, und wer das bestätigt, zählt mit dem Stand von `glow2` weiter und nicht mit seinem:

```fuga clean value=101,202,300,400
(defop glow [(x Int)] -> Int (let [n (+ (prev n 0) x)] n))
(defop glow2 [(x Int)] -> Int (let [n (+ (prev n 0) (* 100 x))] n))
(+ (glow 1) (glow2 1))
;; === swap 2 confirm
(Moved [glow2] [glow])
(defop glow [(x Int)] -> Int (let [n (+ (prev n 0) (* 100 x))] n))
(glow 1)
```
