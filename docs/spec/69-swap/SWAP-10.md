---
type: rule
id: SWAP-10
title: "Gleicher Name bei anderem Zweig"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 4"
implementation: "`found` ([[SWAP-08]]) gibt einer Stelle, die B nicht hat, die Stelle mit demselben Namen, wo der Name in A und in B im Körper eindeutig ist"
---
# SWAP-10 Gleicher Name bei anderem Zweig

> (b) Gleicher Name bei anderem Zweig, wenn der Name im Körper auf beiden Seiten eindeutig ist.

Aus Schritt 4, Satz 3 ([[ADR-0074]], Satz N41). Z7, *Ein `if` um die Stelle*: `a` steht in Fassung B in einem Zweig und zählt weiter. Fassung B gibt hier das Zehnfache aus, damit man sieht, dass sie läuft:

```fuga clean value=1,2,3,40,50,60
(let [t (+ (prev t 0) 1)
      a (+ (prev a 0) 1)]
  a)
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (let [a (+ (prev a 0) 1)] (* 10 a)) 0))
```

Wie viele andere Namen der Körper bindet, zählt dabei nicht:

```fuga clean value=3,6,9,48,60,72
(let [t (+ (prev t 0) 1)
      u (+ (prev u 0) 2)
      a (+ (prev a 0) 1)]
  (+ a u))
;; === swap 3
(let [t (+ (prev t 0) 1)
      u (+ (prev u 0) 2)]
  (if (< t 100) (let [a (+ (prev a 0) 1)] (+ (* 10 a) u)) 0))
```

Der Name des Operators zählt nicht dazu; ihn bindet nicht der Körper. `zaehl` steht hier in jeder Fassung einmal im Körper, und die Instanz in seinem Ausdruck zählt weiter, in Fassung B in Zehnerschritten:

```fuga clean value=1,2,3,13,23
(defop schritte [(d Int)] -> Int (let [n (+ (prev n 0) d)] n))
(defop zaehl [(d Int)] -> Int
  (let [zaehl (+ 0 (schritte d))] zaehl))
(zaehl 1)
;; === swap 3
(defop schritte [(d Int)] -> Int (let [n (+ (prev n 0) d)] n))
(defop zaehl [(d Int)] -> Int
  (let [q (let [zaehl (+ 0 (schritte (* 10 d)))] zaehl)] q))
(zaehl 1)
```

Ist der Name auf einer Seite nicht eindeutig, findet der Swap die Zelle nicht, und ohne `confirm` wird er abgelehnt:

```fuga clean value=1,2,3,4,5,6
(let [t (+ (prev t 0) 1)
      a (+ (prev a 0) 1)]
  a)
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (let [a (+ (prev a 0) 1)] (* 10 a)) (let [a (+ (prev a 0) 1)] a)))
```

Es zählen nur Zellen. Das zweite `a` liest hier kein `prev`, also hält es keine ([[SWAP-12]]), und das erste zählt weiter:

```fuga clean value=1,2,3,40,50,60
(let [t (+ (prev t 0) 1)
      a (+ (prev a 0) 1)]
  a)
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (let [a (+ (prev a 0) 1)] (* 10 a)) (let [a 0] a)))
```
