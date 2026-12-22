---
type: rule
id: STEP-41
title: "Zustand in einem Schritt beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`in_sequence` in [[STEP-34]]"
---
# STEP-41 Zustand in einem Schritt beim Swap

> Ein Swap ordnet Zustand in einem Warteschritt oder in einem Schritt, der dauert, dem Gegenstück dieses Schritts zu.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu S34. In dem Schritt gilt, was für den Körper eines Operators gilt ([[SWAP-04]] bis [[SWAP-20]]). Der Zähler steht im zweiten Schritt; vorn kommt einer mit demselben Zähler dazu, und er zählt weiter:

```fuga clean value=1,2,3,2,4,6,8,10
(sequence
  (stay (let [h (+ (prev h 0) 1)] h) :for 0.05)
  (stay (let [h (+ (prev h 0) 2)] h)))
;; === swap 5
(sequence
  (stay (let [h (+ (prev h 0) 3)] h) :for 0.05)
  (stay (let [h (+ (prev h 0) 1)] h) :for 0.05)
  (stay (let [h (+ (prev h 0) 2)] h)))
```

Hat der Schritt sein Gegenstück, fehlt darin aber der Zustand, ist nur dieser ein Verlust ([[SWAP-12]]); mit der Bestätigung bleibt der Ablauf, wo er war:

```fuga clean value=0,0,0,1,2,8,8,8
(sequence
  (stay 0 :for 0.05)
  (stay (let [h (+ (prev h 0) 1)] h) :step b))
;; === swap 5 confirm
(sequence
  (stay 0 :for 0.05)
  (stay 8 :step b))
```

```fuga clean value=0,0,0,1,2,3,4,5
(sequence
  (stay 0 :for 0.05)
  (stay (let [h (+ (prev h 0) 1)] h) :step b))
;; === swap 5
(sequence
  (stay 0 :for 0.05)
  (stay 8 :step b))
```

Auch was in einem Schritt steht und nicht neu gerechnet werden muss, findet er so wieder ([[INCR-40]]):

```pycon
>>> report('''(sequence (stay 0 :for 0.03) (stay (count [1 2])))
... ;; === swap 4
... (sequence (stay 9 :for 0.03) (stay 0 :for 0.03) (stay (count [1 2])))''', ticks=6)
- - L S S S  (count [1 2])
- - L S S S  [1 2]
```

Zustand außerhalb des Ablaufs und Zustand in einem Schritt verwechselt der Swap nicht, auch wo beide gleich heißen. Mit dem Schritt verliert der Ablauf seinen Zähler `x`, und der andere zählt weiter:

```fuga clean value=11,22,33,40,50,60
(+ (sequence (stay (let [x (+ (prev x 0) 1)] x)))
   (let [x (+ (prev x 0) 10)] x))
;; === swap 3 confirm
(+ (sequence (stay 0))
   (let [x (+ (prev x 0) 10)] (+ x 0)))
```

Ebenso ein Name, den der Ablauf hält, und derselbe Name in einem seiner Schritte:

```fuga clean value=1,2,5,50,50
(sequence (stay (let [x (+ (prev x 0) 1)] x) :for 0.0333) (let [x 5] (stay x :step b)))
;; === swap 3
(sequence (stay 0 :for 0.0333) (let [x 5] (stay (* 10 x) :step b)))
```
