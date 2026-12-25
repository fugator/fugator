---
type: rule
id: SWAP-42
title: "Ein Element in einer Stelle"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`behind_call` ([[69-swap]])"
---
# SWAP-42 Ein Element in einer Stelle

> `(key k)` nach einem `for-each` nennt das Element mit diesem Schlüssel.

Satz 10 ([[ADR-0144]]), nach N8 („Element als `(key 7)`“). Nur das Element mit dem Schlüssel 2 wird zu einem eigenen Zähler neben den Elementen; die Zelle von 1 bleibt ihre:

```fuga clean value=3,6,27,48
(let [alle (for-each [x [1 2] :key x]
             (let [n (+ (prev n 0) x)] n))]
  (fold 0 alle (fn [a b] (+ a b))))
;; === swap 2
(Moved [main alle for-each (key 2) n] [main zwei])
(let [zwei (+ (prev zwei 0) 20)
      alle (for-each [x [1] :key x]
             (let [n (+ (prev n 0) x)] n))]
  (+ zwei (fold 0 alle (fn [a b] (+ a b)))))
```

Ein Schlüssel kann auch ein Text sein:

```fuga clean value=[1|1],[2|2],[12|102]
(for-each [x ["a" "b"] :key x]
  (let [n (+ (prev n 0) 1)] n))
;; === swap 2
(Moved [main for-each (key "a") n] [main for-each (key "a") m])
(Moved [main for-each (key "b") n] [main for-each (key "b") m])
(for-each [x ["a" "b"] :key x]
  (let [m (+ (prev m 0) (if (= x "a") 10 100))] m))
```

Ob es ein Element mit dem Schlüssel gibt, zeigt erst der nächste Tick. Fehlt es dort, geht der Zustand wie der eines Elements, das verschwindet ([[SWAP-07]]), und niemand fragt:

```fuga clean value=[1|1],[2|2],[1|3],[2|4]
(for-each [x [1 2] :key x]
  (let [n (+ (prev n 0) 1)] n))
;; === swap 2
(Moved [main for-each (key 1) n] [main for-each (key 9) n])
(for-each [x [1 2] :key x]
  (let [n (+ (prev n 0) 1)] n))
```

Was er in einem Element nennt, zählt dort für die übrigen Schritte nicht mit ([[SWAP-36]]):

```fuga clean value=[101|102],[202|204],[1212|1224],[2222|2244]
(for-each [x [1 2] :key x]
  (+ (if true (let [n (+ (prev n 0) x)] n) 0)
     (let [n (+ (prev n 0) 100)] n)))
;; === swap 2
(Moved [main for-each (key 1) (then) n] [main for-each (key 1) m])
(Moved [main for-each (key 2) (then) n] [main for-each (key 2) m])
(for-each [x [1 2] :key x]
  (+ (let [m (+ (prev m 0) (* 10 x))] m)
     (if true (let [n (+ (prev n 0) 1000)] n) 0)))
```
