---
type: rule
id: SWAP-40
title: "Nummern in einer Stelle"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`meant` ([[69-swap]]); `nodes_of` und `bound_in` geben die Reihenfolge"
---
# SWAP-40 Nummern in einer Stelle

> `(name n)` zählt unter dem, was an derselben Bindung und in denselben Zweigen steht, in der Reihenfolge des umgeschriebenen Textes die Aufrufe und Formen mit diesem Kopf und, wo keine stehen, die Bindungen mit diesem Namen.

Satz 7 ([[ADR-0144]]), nach N8 („Nummer als `(glow 2)`“). Der zweite `zaehler` bekommt einen Namen; der erste bleibt, wie er ist:

```fuga clean value=11,22,133,144
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(+ (zaehler 1) (zaehler 10))
;; === swap 2
(Moved [main (zaehler 2)] [main zehner])
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(let [zehner (zaehler 10)]
  (+ (zaehler 1) zehner 100))
```

Der Aufruf an der Bindung `a` heißt `[main a zaehler]` und zählt unten im `let` nicht mit; dort ist `(zaehler 10)` der erste:

```fuga clean value=11,22,133,144
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(let [a (zaehler 1)]
  (+ a (zaehler 10)))
;; === swap 2
(Moved [main (zaehler 1)] [main b])
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(let [a (zaehler 1)
      b (zaehler 10)]
  (+ a b 100))
```

Ein `|>` zählt wie die Aufrufe, für die es steht ([[REWRITE-02]]). `(|> 0 (f 1) (f 100))` ist `(f (f 0 1) 100)`; der erste Aufruf darin ist der äußere, der mit der 100, und der zweite der mit der 1:

```fuga clean value=101,202,1303,1404
(defop f [(x Int) (s Int)] -> Int
  (let [n (+ (prev n 0) s)] (+ x n)))
(|> 0 (f 1) (f 100))
;; === swap 2
(Moved [main (f 2)] [main eins])
(defop f [(x Int) (s Int)] -> Int
  (let [n (+ (prev n 0) s)] (+ x n)))
(let [eins (f 0 1)]
  (+ 1000 (|> eins (f 100))))
```

Auch ein Record, der gebaut wird, ist ein Aufruf mit seinem Namen als Kopf. Eine Zahl steht in keinem Muster ([[MATCH-01]]), und darum ist `(Punkt 2)` kein Zweig ([[SWAP-41]]):

```fuga clean value=11,22,133,144
(defrecord Punkt (x Int))
(defop summe [(a Punkt) (b Punkt)] -> Int (+ a.x b.x))
(summe (Punkt :x (let [n (+ (prev n 0) 1)] n))
       (Punkt :x (let [n (+ (prev n 0) 10)] n)))
;; === swap 2
(Moved [main (Punkt 2)] [main zehner])
(defrecord Punkt (x Int))
(defop summe [(a Punkt) (b Punkt)] -> Int (+ a.x b.x))
(let [zehner (Punkt :x (let [n (+ (prev n 0) 10)] n))]
  (+ 100 (summe (Punkt :x (let [n (+ (prev n 0) 1)] n)) zehner)))
```

Ohne Nummer nennt `[main zaehler]` hier beide, und der Zuordnungshinweis hat keine Wirkung ([[SWAP-45]]):

```fuga finding=W-SWAP-01@5 value=11,22,33,44
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(+ (zaehler 1) (zaehler 10))
;; === swap 2
(Moved [main zaehler] [main zehner])
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(let [zehner (zaehler 100)]
  (+ (zaehler 1) zehner))
```

Bindungen zählt eine Nummer nur, wo kein Aufruf so heißt. Hier hat jeder Zweig von zwei `if` ein `n`:

```fuga clean value=101,202,1303,1404
(+ (if true (let [n (+ (prev n 0) 1)] n) 0)
   (if true (let [n (+ (prev n 0) 100)] n) 0))
;; === swap 2
(Moved [main (then) (n 1)] [main (then) a])
(Moved [main (then) (n 2)] [main (then) b])
(+ 1000
   (if true (let [a (+ (prev a 0) 1)] a) 0)
   (if true (let [b (+ (prev b 0) 100)] b) 0))
```

Steht ein Aufruf mit diesem Namen da, zählt sie nur Aufrufe, auch wenn es weniger sind. `[main (z 2)]` ist hier kein `z` aus einem `let`, sondern nennt nichts:

```fuga finding=W-SWAP-01@6 value=111,222,333,444
(defop z [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(+ (z 1)
   (let [z (+ (prev z 0) 10)] z)
   (let [z (+ (prev z 0) 100)] z))
;; === swap 2
(Moved [main (z 2)] [main q])
(defop z [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [q (+ (prev q 0) 100)]
  (+ 1000 (z 1) (let [z (+ (prev z 0) 10)] z) q))
```

Auf dem Weg kann ein Aufruf eine Nummer haben:

```fuga clean value=11,22,133,144
(defop z [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(+ (z 1) (z 10))
;; === swap 2
(Moved [main (z 1) n] [main (z 1) m])
(Moved [main (z 2) n] [main (z 2) m])
(defop z [(s Int)] -> Int (let [m (+ (prev m 0) s)] m))
(+ 100 (z 1) (z 10))
```

Eine Bindung auf dem Weg hat keine, und `[main (a 1) n]` nennt nichts:

```fuga finding=W-SWAP-01@3 value=1,2,3,4
(let [a (let [n (+ (prev n 0) 1)] n)] a)
;; === swap 2
(Moved [main (a 1) n] [main (a 1) m])
(let [a (let [m (+ (prev m 0) 10)] m)] a)
```

`(x Int)` im Kopf eines `defop` ist kein Aufruf. `[delta (x 1)]` ist darum der Eingang `x`:

```fuga clean value=1,1,101,101
(defop delta [(x Int)] -> Int (- x (prev x 0)))
(let [t (+ (prev t 0) 1)] (delta t))
;; === swap 2
(Moved [delta (x 1)] [delta (wert 1)])
(defop delta [(wert Int)] -> Int (+ 100 (- wert (prev wert 0))))
(let [t (+ (prev t 0) 1)] (delta t))
```
