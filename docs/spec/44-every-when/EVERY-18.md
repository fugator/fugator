---
type: rule
id: EVERY-18
title: "Ein Körper mit Zustand oder send wartet"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N6"
implementation: "`pure_body` ([[69-swap]]) sieht, ob der Körper Zustand oder eine Wirkung erreicht ([[53-purity]], [[PORT-22]]); nur sonst schreibt `swap` ihn auf ([[EVERY-16]])"
---
# EVERY-18 Ein Körper mit Zustand oder send wartet

> Ein Körper mit Zustand oder `send` wartet auf seine Bedingung.

Aus N6, Satz 3 ([[ADR-0074]], Satz N55). Ein Körper `(let [c (+ (prev c 0) 1)] (* c x))` statt `x` in F5, der nach Tick 2 zu `(* c (+ x 1))` wird, läuft in Tick 3 nicht:

```fuga clean value=10,10,10,10,102,102
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) (let [c (+ (prev c 0) 1)] (* c x)))]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) (let [c (+ (prev c 0) 1)] (* c (+ x 1))))]
  h)
```

Der Zustand kann auch in einem Aufruf stehen, hier am Anfang eines `|>`; der geänderte Körper läuft nicht:

```fuga clean value=2,2,2,2,2,2
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [t (+ (prev t 0) 1)
      v (every-when (= t 1) (|> (schritte 1) (+ 1)))]
  v)
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [t (+ (prev t 0) 1)
      v (every-when (= t 1) (|> (schritte 1) (+ 2)))]
  v)
```

Ebenso ein Körper mit einem `send` ([[62-effects]]): Er sendet in Tick 1 und dann erst wieder in Tick 5, nicht in Tick 3. `main` liest den Port einen Tick später ([[PORT-03]]):

```fuga clean value=0,10,10,10,10,51
(defisland a :tick 60
  :out [(o Int :init 0)]
  (let [t (+ (prev t 0) 1)
        h (every-when (= t 5) (let [x (* 10 t)] (send x -> o) x))]
    h))
(port a o)
;; === swap 2
(defisland a :tick 60
  :out [(o Int :init 0)]
  (let [t (+ (prev t 0) 1)
        h (every-when (= t 5) (let [x (* 10 t)] (send (+ x 1) -> o) x))]
    h))
(port a o)
```
