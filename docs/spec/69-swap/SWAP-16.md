---
type: rule
id: SWAP-16
title: "Was der Swap nicht berührt, bleibt stehen"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "kern 7 Nr. 19"
implementation: "kein eigener Code: `swap` ([[69-swap]]) legt jede Zelle, die es zuordnet, mit ihrem Wert in den neuen Lauf; die Bewährungszeit kennt das Modell nicht (Kasten `probation`)"
---
# SWAP-16 Was der Swap nicht berührt, bleibt stehen

> Was der Swap nicht berührt und was die Zuordnung wiederfindet, bleibt stehen; was die alte Fassung hielt, bleibt bis zum Ende der Bewährungszeit.

Aus kern 7 Nr. 19, Satz 2 ([[ADR-0074]], Satz N47). Die zweite Hälfte, die Bewährungszeit, gehört zum Ablauf eines Swaps (Kasten `probation` in [[69-swap]]). Z7, *Ein `if` um die Stelle*: `a` steht nach dem Swap auf 3 und zählt weiter, und `t`, das der Swap nicht berührt, auch:

```fuga clean value=11,22,33,404,505,606
(let [t (+ (prev t 0) 1)
      a (+ (prev a 0) 1)]
  (+ (* 10 t) a))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (let [a (+ (prev a 0) 1)] (+ (* 100 t) a)) 0))
```
