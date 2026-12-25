---
type: rule
id: SWAP-49
title: "Jedes Element"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "den Schlüssel `None`, jedes Element, setzt `by_hint` ([[69-swap]]) ein"
---
# SWAP-49 Jedes Element

> Steht nach einem `for-each` kein Schlüssel, gilt der Zuordnungshinweis in jedem Element.

Satz 11 ([[ADR-0144]]). `n` heißt jetzt `stand`, in jedem Element:

```fuga clean value=[1|2],[2|4],[12|24],[22|44]
(for-each [x [1 2]]
  (let [n (+ (prev n 0) x)] n))
;; === swap 2
(Moved [main for-each n] [main for-each stand])
(for-each [x [1 2]]
  (let [stand (+ (prev stand 0) (* 10 x))] stand))
```

Was neben den Elementen steht, meint er nicht. `u` in der Liste des `for-each` geht nach seinem Namen und zählt mit dem neuen Schritt weiter:

```fuga clean value=[1],[3],[15],[37]
(for-each [x [(let [u (+ (prev u 0) 1)] u)]]
  (let [n (+ (prev n 0) x)] n))
;; === swap 2
(Moved [main for-each n] [main for-each m])
(for-each [x [(let [u (+ (prev u 0) 10)] u)]]
  (let [m (+ (prev m 0) x)] m))
```

Die Variable des `for-each` selbst, wenn ein `prev` sie liest:

```fuga clean value=[1|2],[1|2],[101|102],[101|102]
(let [t (+ (prev t 0) 1)]
  (for-each [x [t (* 2 t)]] (- x (prev x 0))))
;; === swap 2
(Moved [main for-each x] [main for-each y])
(let [t (+ (prev t 0) 1)]
  (for-each [y [t (* 2 t)]] (+ 100 (- y (prev y 0)))))
```

Von zwei `n` in jedem Element nennt er das im Zweig; das andere findet sich an seinem Namen ([[SWAP-36]]):

```fuga clean value=[101|102],[202|204],[1212|1224],[2222|2244]
(for-each [x [1 2]]
  (+ (if true (let [n (+ (prev n 0) x)] n) 0)
     (let [n (+ (prev n 0) 100)] n)))
;; === swap 2
(Moved [main for-each (then) n] [main for-each m])
(for-each [x [1 2]]
  (+ (let [m (+ (prev m 0) (* 10 x))] m)
     (if true (let [n (+ (prev n 0) 1000)] n) 0)))
```
