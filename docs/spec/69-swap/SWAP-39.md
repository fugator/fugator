---
type: rule
id: SWAP-39
title: "Die Segmente einer Stelle"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`segments` ([[69-swap]]) liest die Segmente, `stands_for` und `behind_call` finden, was sie nennen"
---
# SWAP-39 Die Segmente einer Stelle

> Nach dem ersten Segment nennt eine Stelle für jeden Körper auf dem Weg, von außen nach innen, die äußerste Bindung, in deren Ausdruck das Genannte steht, dann die Zweige zu ihm und zuletzt seinen Namen: den einer Bindung oder den Kopf eines Aufrufs oder einer Form.

Satz 6 ([[ADR-0144]]), nach N8 („Island, Bindung, Operator (mit Nummer, wo nötig), Element-Schlüssel, Zweig, Schritt, Name“) und der Stelle aus [[SWAP-08]]. `n` steht im Ausdruck von `a`, innen noch in dem von `k`; genannt wird nur die äußerste Bindung, `[main a n]`:

```fuga clean value=1,2,12,22
(let [a (let [k (let [n (+ (prev n 0) 1)] n)] k)] a)
;; === swap 2
(Moved [main a n] [main a m])
(let [a (let [k (let [m (+ (prev m 0) 10)] m)] k)] a)
```

`[main a k n]` nennt darum nichts ([[SWAP-45]]):

```fuga finding=W-SWAP-01@3 value=1,2,3,4
(let [a (let [k (let [n (+ (prev n 0) 1)] n)] k)] a)
;; === swap 2
(Moved [main a k n] [main a m])
(let [a (let [k (let [m (+ (prev m 0) 10)] m)] k)] a)
```

Ebenso ein Aufruf: `z` steht im Ausdruck von `k`, und genannt wird `a`.

```fuga clean value=1,2,12,22
(defop z [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [a (let [k (z 1)] k)] a)
;; === swap 2
(Moved [main a z] [main zaehler])
(defop z [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [zaehler (z 10)
      a (let [k zaehler] k)]
  a)
```

Eine Form dazwischen steht nicht in der Stelle, denn sie hat keinen Körper für sich: `[main n]` und nicht `[main reset-when n]` (N8: „`frame`, `reset-when` und `every-when` sind keine Segmente“).

```fuga clean value=1,2,12,22
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 9) (let [n (+ (prev n 0) 1)] n)))
;; === swap 2
(Moved [main n] [main m])
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 9) (let [m (+ (prev m 0) 10)] m)))
```

```fuga finding=W-SWAP-01@4 value=1,2,3,4
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 9) (let [n (+ (prev n 0) 1)] n)))
;; === swap 2
(Moved [main reset-when n] [main m])
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 9) (let [m (+ (prev m 0) 10)] m)))
```

Die Bindung steht vor dem Zweig, wie in N8, auch wo im Text der Zweig außen steht:

```fuga clean value=1,2,12,22
(if true
  (let [a (let [n (+ (prev n 0) 1)] n)] a)
  0)
;; === swap 2
(Moved [main a (then) n] [main a (then) m])
(if true
  (let [a (let [m (+ (prev m 0) 10)] m)] a)
  0)
```

```fuga finding=W-SWAP-01@5 value=1,2,3,4
(if true
  (let [a (let [n (+ (prev n 0) 1)] n)] a)
  0)
;; === swap 2
(Moved [main (then) a n] [main (then) a m])
(if true
  (let [a (let [m (+ (prev m 0) 10)] m)] a)
  0)
```

Durch einen Aufruf geht der Weg in den Körper seines `defop`: `[main licht weich s]` ist die Zelle `s` in dem Aufruf von `weich`, der im Ausdruck von `licht` steht. Ein Name kann auch der Kopf einer Form sein, wie sie im umgeschriebenen Baum steht ([[REWRITE-02]]): `(every 2 k)` heißt dort `every-when`. Hier hält das `prev` selbst die Zelle:

```fuga finding=W-ZUSTAND-03@3,W-ZUSTAND-03@8 value=1,4,107,110
(let [t (+ (prev t 0) 1)
      a (+ t
           (prev (* 2 t) 0))]
  a)
;; === swap 2
(Moved [main a prev] [main vorher])
(let [t (+ (prev t 0) 1)
      vorher (prev (* 2 t) 0)
      a (+ t vorher 100)]
  a)
```

```fuga clean value=10,10,30,130,150
(let [t (+ (prev t 0) 1)]
  (+ 0 (every 2 (* 10 t))))
;; === swap 3
(Moved [main every-when] [main takt])
(let [t (+ (prev t 0) 1)
      takt (every 2 (* 10 t))]
  (+ 100 takt))
```

Ein `hold-when` steht dort als `let` ([[REWRITE-03]]) und heißt in einer Stelle so. Von zweien bekommt das erste einen Namen:

```fuga clean value=0,2,6,8,110,112
(let [t (+ (prev t 0) 1) x (+ (hold-when (> t 1) t :init 0) (hold-when (> t 2) t :init 0))] x)
;; === swap 4
(Moved [main x (let 1)] [main draht])
(let [t (+ (prev t 0) 1) draht (hold-when (> t 1) t :init 0) x (+ draht (hold-when (> t 2) t :init 0))] (+ 100 x))
```

Ebenso heißt ein `when` dort `if`, und `[main when]` nennt nichts:

```fuga clean effects=1->p,2->p,12->p,22->p
(when true (send (let [n (+ (prev n 0) 1)] n) -> p))
;; === swap 2
(Moved [main if] [main a])
(let [a (when true (send (let [n (+ (prev n 0) 10)] n) -> p))] a)
```

```fuga finding=W-SWAP-01@3 effects=1->p,2->p,3->p,4->p
(when true (send (let [n (+ (prev n 0) 1)] n) -> p))
;; === swap 2
(Moved [main when] [main a])
(let [a (when true (send (let [n (+ (prev n 0) 10)] n) -> p))] a)
```

In einem Programm aus Modulen nennt eine Stelle einen Operator, wie sein `defop` ihn schreibt:

```fuga clean value=1.0,2.0,12.0,22.0
(module haupt)
(use fx)
(let [a (glow 1.0)] a)
;; ---
(module fx)
(defop glow [(x Float)] -> Float (let [n (+ (prev n 0.0) x)] n))
;; === swap 2
(module haupt)
(use fx)
(Moved [main a glow n] [main a glow m])
(let [a (glow 1.0)] a)
;; ---
(module fx)
(defop glow [(x Float)] -> Float (let [m (+ (prev m 0.0) (* 10.0 x))] m))
```
