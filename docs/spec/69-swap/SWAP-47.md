---
type: rule
id: SWAP-47
title: "Eine Stelle, die mit einem defop beginnt"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`frame` ([[69-swap]]) gibt jeder Instanz die Zuordnungshinweise ihres `defop`"
---
# SWAP-47 Eine Stelle, die mit einem defop beginnt

> Beginnt eine Stelle mit einem `defop`, gilt der Zuordnungshinweis in jeder seiner Instanzen.

Satz 5 ([[ADR-0144]]). Im Körper von `zaehler` heißt `n` jetzt `stand`. Beide Instanzen behalten ihre Zelle:

```fuga clean value=11,22,132,242
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(+ (zaehler 1) (zaehler 10))
;; === swap 2
(Moved [zaehler n] [zaehler stand])
(defop zaehler [(schritt Int)] -> Int
  (let [stand (+ (prev stand 0) (* 10 schritt))] stand))
(+ (zaehler 1) (zaehler 10))
```

Über den Aufruf genannt, gilt er nur in dieser Instanz; die Zelle der anderen ist verloren, und der Swap wird abgelehnt:

```fuga clean value=11,22,33,44
(defop zaehler [(schritt Int)] -> Int
  (let [n (+ (prev n 0) schritt)] n))
(let [a (zaehler 1) b (zaehler 10)] (+ a b))
;; === swap 2
(Moved [main a zaehler n] [main a zaehler stand])
(defop zaehler [(schritt Int)] -> Int
  (let [stand (+ (prev stand 0) schritt 100)] stand))
(let [a (zaehler 1) b (zaehler 10)] (+ a b))
```

Der Name des `defop` steht nicht in seinem Körper; eine Bindung darin darf heißen wie er:

```fuga clean value=1,2,12,22
(defop zaehler [] -> Int
  (let [zaehler (+ (prev zaehler 0) 1)] zaehler))
(+ 0 (zaehler))
;; === swap 2
(Moved [zaehler zaehler] [zaehler stand])
(defop zaehler [] -> Int
  (let [stand (+ (prev stand 0) 10)] stand))
(+ 0 (zaehler))
```

Auch ein Eingang ist eine Zelle, wenn ein `prev` ihn liest:

```fuga clean value=1,1,101,101
(defop delta [(x Int)] -> Int (- x (prev x 0)))
(let [t (+ (prev t 0) 1)] (delta t))
;; === swap 2
(Moved [delta x] [delta wert])
(defop delta [(wert Int)] -> Int (+ 100 (- wert (prev wert 0))))
(let [t (+ (prev t 0) 1)] (delta t))
```

Liest ihn in der neuen Fassung keines mehr, ist sie verloren, und der Swap wird abgelehnt:

```fuga clean value=1,1,1,1
(defop delta [(x Int)] -> Int (- x (prev x 0)))
(let [t (+ (prev t 0) 1)] (delta t))
;; === swap 2
(Moved [delta x] [delta wert])
(defop delta [(wert Int)] -> Int (+ 100 wert))
(let [t (+ (prev t 0) 1)] (delta t))
```

In jeder Instanz zählt das Genannte auch für die übrigen Schritte nicht mit ([[SWAP-36]]):

```fuga clean value=101,202,1212,2222
(defop z [] -> Int
  (+ (if true (let [n (+ (prev n 0) 1)] n) 0)
     (let [n (+ (prev n 0) 100)] n)))
(let [a (z)] a)
;; === swap 2
(Moved [main a z (then) n] [main a z m])
(defop z [] -> Int
  (+ (let [m (+ (prev m 0) 10)] m)
     (if true (let [n (+ (prev n 0) 1000)] n) 0)))
(let [a (z)] a)
```
