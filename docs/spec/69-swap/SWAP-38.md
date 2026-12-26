---
type: rule
id: SWAP-38
title: "Womit eine Stelle beginnt"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`begins` ([[69-swap]]) findet den Körper"
---
# SWAP-38 Womit eine Stelle beginnt

> Eine Stelle ist ein Vektor und beginnt mit `main`, dem Namen einer Island oder dem eines `defop`.

Satz 4 ([[ADR-0144]]); mit der Island beginnt eine Stelle nach N8. Die Zelle in einer anderen Island:

```fuga clean value=0,1,2,12,22 ticks=5
(defisland a :tick 60 :out [(p Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> p)))
(port a p)
;; === swap 2
(Moved [a n] [a m])
(defisland a :tick 60 :out [(p Int :init 0)]
  (let [m (+ (prev m 0) 10)] (send m -> p)))
(port a p)
```

Eine Island und ein `defop` dürfen gleich heißen; `[a n]` ist die Zelle in dem, was ein `n` hat, hier im `defop`:

```fuga clean value=1,3,13,23
(defop a [(x Int)] -> Int (let [n (+ (prev n 0) x)] n))
(defisland a :tick 60 :out [(p Int :init 0)] (send 1 -> p))
(+ (port a p) (a 1))
;; === swap 2
(Moved [a n] [a m])
(defop a [(x Int)] -> Int (let [m (+ (prev m 0) (* 10 x))] m))
(defisland a :tick 60 :out [(p Int :init 0)] (send 1 -> p))
(+ (port a p) (a 1))
```
