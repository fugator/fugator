---
type: rule
id: SWAP-33
title: "Ein geändertes `:overflow` gilt sofort"
status: proposed
decisions:
  - "[[ADR-0141]]"
implementation: "`refitted` in [[SWAP-28]], `cut` in [[SWAP-31]]"
---
# SWAP-33 Ein geändertes `:overflow` gilt sofort

> Ändert ein Swap das `:overflow` eines Pools, gilt das neue sofort, auch wenn der Pool schon voll ist.

Der Satz aus [[ADR-0141]]; er beantwortet [[NR-206]]. Der Pool ist nach zwei Ticks voll und lässt die 3 fallen. Der Swap schreibt `:overflow :ring` dazu, und die 4 verdrängt das älteste Element:

```fuga clean value=<1|_>,<1|2>,<1|2>,<4|2>,<4|5>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t])]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [t])]
  ps)
```

Fällt es weg, verfallen neue Elemente wieder ([[COLL-25]]):

```fuga clean value=<1|_>,<1|2>,<3|2>,<3|2>,<3|2>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [t])]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t])]
  ps)
```

Welches das älteste ist, hängt an der Reihenfolge, in der die Plätze belegt wurden, auch vor dem Swap ([[COLL-26]]). Hier leert `filter` im dritten Tick Platz 0, und die 3 füllt ihn; am längsten belegt ist danach Platz 1:

```fuga clean value=<1|_>,<1|2>,<3|2>,<3|4>,<5|4>
(let [t (+ (prev t 0) 1)
      ps (append (filter (prev ps (pool Int :capacity 2 :domain :cpu)) (fn [p] (if (= t 3) (not (= p 1)) true))) [t])]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (append (filter (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) (fn [p] (if (= t 3) (not (= p 1)) true))) [t])]
  ps)
```

Ändert derselbe Swap auch die Kapazität, gilt beides. Erst füllt die 3 den neuen Platz, dann verdrängt die 4:

```fuga clean value=<1|_>,<1|2>,<1|2|3>,<4|2|3>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t])]
  ps)
;; === swap 2
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 3 :domain :cpu :overflow :ring)) [t])]
  ps)
```

Wird er dabei kleiner, verliert er Plätze ([[SWAP-31]]). Mit `confirm` gilt dann beides:

```fuga clean value=<1|_|_>,<1|2|_>,<1|2|3>,<4|2>,<4|5>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 3 :domain :cpu)) [t])]
  ps)
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [t])]
  ps)
```

Ohne Bestätigung wird der ganze Swap abgelehnt ([[SWAP-14]], [[SWAP-29]]), und auch das `:overflow` bleibt das alte:

```fuga clean value=<1|_|_>,<1|2|_>,<1|2|3>,<1|2|3>,<1|2|3>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 3 :domain :cpu)) [t])]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [t])]
  ps)
```

Durch das neue `:overflow` allein geht nichts verloren, auch eine exakte Island braucht dafür keine Bestätigung ([[SWAP-14]]). `main` liest einen Tick später:

```fuga clean value=0,1,1,3,4
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)
        ps (append (prev ps (pool Int :capacity 1 :domain :cpu)) [t])]
    (send (fold 0 ps (fn [a p] (+ a p))) -> n)))
(port a n)
;; === swap 2
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)
        ps (append (prev ps (pool Int :capacity 1 :domain :cpu :overflow :ring)) [t])]
    (send (fold 0 ps (fn [a p] (+ a p))) -> n)))
(port a n)
```

Wie bei der `:capacity` ([[SWAP-28]]) zählt der `pool`, aus dem der Pool der Zelle kommt, nicht der Startwert eines `prev`, das ihn nur liest:

```fuga clean value=<7|8>,<1|7>,<8|7>,<8|7>
(let [t (+ (prev t 0) 1)
      a (append (pool Int :capacity 2 :domain :cpu) [t])]
  (append (prev a (pool Int :capacity 2 :domain :cpu)) [7 8]))
;; === swap 2
(let [t (+ (prev t 0) 1)
      a (append (pool Int :capacity 2 :domain :cpu :overflow :ring) [t])]
  (append (prev a (pool Int :capacity 2 :domain :cpu)) [7 8]))
```

Es gilt auch für einen Pool, der noch aus einer früheren Fassung stammt: Hier wartet der Körper nach dem ersten Swap darauf zu laufen, und nach dem zweiten ist er nicht mehr rein ([[EVERY-16]]). Der Pool, den das `every-when` hält, bleibt der mit der 1, und die 9 verdrängt sie:

```fuga clean value=1,1,0,9,9
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (sum (append (every-when (= t 1) (append (pool Int :capacity 1 :domain :cpu) [1])) [9]))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (sum (append (every-when (= t 1) (append (pool Int :capacity 1 :domain :cpu :overflow :ring) [1])) [9]))))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (sum (append (every-when (= t 1) (append (pool Int :capacity 1 :domain :cpu :overflow :ring) [(prev t 0)])) [9]))))
```

Ändert der Swap an keinem `pool` etwas, sondern nur, welchen der Startwert nimmt, bleibt der Pool, wie er ist, denn den Startwert nimmt ein `prev` nur beim ersten Mal und nach einem Reset ([[PREV-01]]):

```fuga clean value=<1>,<1>,<1>,<1>
(let [t (+ (prev t 0) 1)
      ring false
      ps (append (prev ps (if ring (pool Int :capacity 1 :domain :cpu :overflow :ring) (pool Int :capacity 1 :domain :cpu))) [t])]
  ps)
;; === swap 2
(let [t (+ (prev t 0) 1)
      ring true
      ps (append (prev ps (if ring (pool Int :capacity 1 :domain :cpu :overflow :ring) (pool Int :capacity 1 :domain :cpu))) [t])]
  ps)
```

Ändert er einen und kann der Pool der Zelle aus mehreren kommen, die danach Verschiedenes sagen, hält das Modell an (Kasten `shapes` in [[69-swap]]):

```fuga clean open=shapes ticks=3
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (if true (pool Int :capacity 2 :domain :cpu) (pool Int :capacity 2 :domain :cpu))) [t])]
  ps)
;; === swap 2
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (if true (pool Int :capacity 2 :domain :cpu :overflow :ring) (pool Int :capacity 2 :domain :cpu))) [t])]
  ps)
```
