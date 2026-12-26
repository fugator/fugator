---
type: rule
id: STATES-30
title: "Der Tick eines Wechsels"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.goes_on` und `Tick.ask` in [[94-states]]"
---
# STATES-30 Der Tick eines Wechsels

> In dem Tick, in dem der Zustand wechselt, rechnet, was hinter `:when` und `:after` steht, erst in den Gruppen, die auf den alten Zustand passen, mit diesem und seiner Zeit, dann in denen, die nur auf den neuen passen, mit dem neuen.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 3), zu S15: In diesem Tick gelten zwei Zustände, und [[STATES-17]] sagt nicht, welcher zählt. Es ist gleich, ob ein Event oder eine Bedingung den Zustand wechselt. Hier zählt `k` in Tick 2 noch als 0, und in Tick 3 ist es gewachsen:

```fuga clean value=[0|0],[0|0],[5|5],[6|6],[7|7]
(defenum Z (Zahl Int))
(defenum T (Los))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(let [n (+ (prev n -1) 1)
      a (states (Zahl 0) :events (port pult op)
          ((Zahl k) (to (Zahl (+ k 5)) :on (Los)) (to (Zahl (+ k 1)) :when (> k (prev k k)))))
      b (states (Zahl 0)
          ((Zahl k) (to (Zahl (+ k 5)) :when (= n 2)) (to (Zahl (+ k 1)) :when (> k (prev k k)))))]
  (match a ((Zahl x) (match b ((Zahl y) [x y])))))
;; @ 3 pult op (Los)
```

Beide Gruppen rechnen in Tick 2, die alte zuletzt und die neue zuerst:

```fuga clean value=1,1,2,2 effects=0->p,1->p,2->p;2->q,3->q
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(let [n (+ (prev n -1) 1)]
  (match (states (A) :events (port pult op)
           ((A) (to (B) :on (Go)) (to (B) :when (do (send n -> p) false)))
           ((B) (to (A) :when (do (send n -> q) false))))
    ((A) 1) ((B) 2)))
;; @ 3 pult op (Go)
```

Eine Gruppe, die auf beide passt, rechnet einmal, mit der Zeit des alten. In Tick 2 ist es noch die von `(A)`, zwei Ticks:

```fuga clean value=1,1,2,2 effects=0->p,1->p,2->p,1->p
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         (_ (to (A) :when (do (send (round-int (* 60.0 (seconds (state-time)))) -> p) false)))
         ((A) (to (B) :on (Go))))
  ((A) 1) ((B) 2))
;; @ 3 pult op (Go)
```

Ein Zähler in `(A)` zählt den Tick mit, in dem es hinausgeht. Bis zum Halt in Tick 2 sind es drei, und nach dem `back-to` in Tick 4 kommt er in Tick 5 auf fünf:

```fuga clean value=1,1,2,2,1,3
(defenum Z (A) (B) (C))
(defenum T (Halt) (Weiter))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         ((A) (to (B) :on (Halt)) (to (C) :when (= (let [k (+ (prev k 0) 1)] k) 5)))
         ((B) (back-to (A) :on (Weiter))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 3 pult op (Halt)
;; @ 7 pult op (Weiter)
```
