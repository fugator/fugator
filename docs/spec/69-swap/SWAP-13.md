---
type: rule
id: SWAP-13
title: "Neue Zellen beginnen mit ihrem Startwert"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 6"
implementation: "kein eigener Code: `begin` ([[65-stored]]) gibt jeder Island der neuen Fassung leere Zellen, und `swap` legt nur die zugeordneten hinein; eine Zelle ohne Wert rechnet ihren Startwert ([[PREV-01]])"
---
# SWAP-13 Neue Zellen beginnen mit ihrem Startwert

> Neue Zellen beginnen mit ihrem Startwert.

Aus Schritt 6, Satz 3 ([[ADR-0074]], Satz N44). Z7, *Neue Zelle beginnt frisch*: `m` beginnt nach dem Swap bei 0 und zählt in Zehnerschritten, `n` zählt weiter:

```fuga clean value=1,2,3,14,25,36
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [n (+ (prev n 0) 1)
      m (+ (prev m 0) 10)]
  (+ n m))
```

Ein Name, den erst Fassung B mit `prev` liest, war vorher keine Zelle ([[SWAP-12]]). Er beginnt neu, auch wenn A ihn schon band:

```fuga clean value=[10|20],[10|20],[10|20],[15|25],[11|22]
(for-each [x [1 2]] (* 10 x))
;; === swap 3
(for-each [x [1 2]] (+ (* 10 x) (prev x 5)))
```
