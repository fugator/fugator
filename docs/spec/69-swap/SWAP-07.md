---
type: rule
id: SWAP-07
title: "Elemente über ihren Schlüssel"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 3"
implementation: "`instances` ([[SWAP-04]]) ordnet ein `for-each` wie eine Instanz zu, und `frame` ([[69-swap]]) gibt jedem Element die Zellen des Elements mit demselben Schlüssel ([[EACH-29]])"
---
# SWAP-07 Elemente über ihren Schlüssel

> Elemente eines `for-each` über ihren Schlüssel.

Aus Schritt 3, letzter Satz ([[ADR-0074]], Satz N38). Z7, *Elemente über ihren Schlüssel*: Jedes Element zählt mit seinem Schlüssel weiter, jetzt in doppelten Schritten:

```fuga clean value=[1|2|3],[2|4|6],[4|8|12],[6|12|18]
(for-each [x [1 2 3] :key x]
  (let [c (+ (prev c 0) x)] c))
;; === swap 2
(for-each [x [1 2 3] :key x]
  (let [c (+ (prev c 0) (* 2 x))] c))
```

Ein Element mit einem neuen Schlüssel beginnt neu ([[SWAP-13]]); das Element mit dem Schlüssel 1 zählt weiter:

```fuga clean value=[1|2],[2|4],[3|3],[4|6]
(for-each [x [1 2] :key x]
  (let [c (+ (prev c 0) x)] c))
;; === swap 2
(for-each [x [1 3] :key x]
  (let [c (+ (prev c 0) x)] c))
```

Der Körper eines `for-each` ist ein eigener Körper ([[69-swap]]): Ein Name, den er bindet, zählt im umgebenden Körper nicht mit. Das `a` im Körper von `main` ist dort eindeutig und findet seine Zelle im Zweig wieder ([[SWAP-10]]):

```fuga clean value=1,2,3,40,50,60
(let [t  (+ (prev t 0) 1)
      xs (for-each [x [1] :key x] (let [a (+ (prev a 0) x)] a))]
  (let [a (+ (prev a 0) 1)] a))
;; === swap 3
(let [t  (+ (prev t 0) 1)
      xs (for-each [x [1] :key x] (let [a (+ (prev a 0) x)] a))]
  (if (< t 100) (let [a (+ (prev a 0) 1)] (* 10 a)) 0))
```

Ebenso zählt der Name nicht mit, den das `for-each` an jedes Element bindet:

```fuga clean value=1,2,3,40,50,60
(let [t  (+ (prev t 0) 1)
      xs (for-each [a [1]] a)]
  (let [a (+ (prev a 0) 1)] a))
;; === swap 3
(let [t  (+ (prev t 0) 1)
      xs (for-each [a [1]] a)]
  (if (< t 100) (let [a (+ (prev a 0) 1)] (* 10 a)) 0))
```

Der Name, den ein `for-each` an jedes Element bindet, hat seine Stelle im Körper des Elements, auch wenn das `for-each` in Fassung B an anderer Stelle steht. Liest ein `prev` ihn, behält jedes Element diese Zelle:

```fuga clean value=[1|2],[2|4],[2|4],[2|4]
(for-each [x [1 2] :key x]
  (+ x (prev x 0)))
;; === swap 2 confirm
(let [k 0]
  (for-each [x [1 2] :key x]
    (+ x (prev x k))))
```

Diese Stelle hat dort auch ein `let`, das denselben Namen bindet. Benennt Fassung B das Element um und bindet `x` in einem `let`, liest `(prev x 0)` weiter, was `x` vorher war ([[SWAP-08]]):

```fuga clean value=[10|20],[11|22],[11|22],[101|202],[200|400]
(for-each [x [1 2]] (+ (* 10 x) (prev x 0)))
;; === swap 3
(for-each [y [1 2]] (let [x (* 100 y)] (+ x (prev x 0))))
```

Umgekehrt übernimmt der Name des Elements die Zelle eines `let` im Körper. `k` hielt zuletzt 3 und 6:

```fuga clean value=[1|2],[2|4],[3|6],[300|600],[100|200]
(for-each [x [1 2]] (let [k (+ (prev k 0) x)] k))
;; === swap 3
(for-each [k [1 2]] (* 100 (prev k 0)))
```

Liegt ein `for-each` im Element eines anderen, findet jedes innere Element seine Zellen ebenso: im äußeren Element mit demselben Schlüssel das innere mit demselben Schlüssel. Hier zählt jedes der vier Elemente nach dem Swap in doppelten Schritten weiter:

```fuga clean value=[[1|2]|[2|4]],[[2|4]|[4|8]],[[4|8]|[8|16]],[[6|12]|[12|24]]
(for-each [t [1 2] :key t]
  (for-each [x [1 2] :key x]
    (let [c (+ (prev c 0) (* t x))] c)))
;; === swap 2
(for-each [t [1 2] :key t]
  (for-each [x [1 2] :key x]
    (let [c (+ (prev c 0) (* 2 t x))] c)))
```

Ohne `:key` ebenso, mit dem Schlüssel, den jedes Element dann hat ([[EACH-29]]); ein Swap auf denselben Text verliert nichts, und die Zähler laufen weiter:

```fuga clean value=[[1|1]|[1|1]],[[2|2]|[2|2]],[[3|3]|[3|3]],[[4|4]|[4|4]]
(for-each [t [1 2]]
  (for-each [i [1 2]] (let [n (+ (prev n 0) 1)] n)))
;; === swap 2
(for-each [t [1 2]]
  (for-each [i [1 2]] (let [n (+ (prev n 0) 1)] n)))
```
