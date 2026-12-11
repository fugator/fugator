---
type: rule
id: PURE-30
title: "Die Grenze der Tiefe ist wie die Größengrenze"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an jeder Rekursion an (Kasten `recursion` in [[52-defop]]), und die Grenze hat noch keine Schreibweise"
---
# PURE-30 Die Grenze der Tiefe ist wie die Größengrenze

> Für die Tiefe gilt dasselbe.

Der erste Satz der Empfehlung zu P3 ([[ADR-0042]]). „Dasselbe“ ist, was `ne-abschluss.md` 6.6 Punkt 9 für die Größe eines Werts sagt: „Größe ist eine Grenze wie die Rekursionstiefe: … Das lässt sich genau zählen, hängt an keiner Uhr und gehört zur Schrittfunktion. Die Vorgabe ist großzügig, die Island kann sie ändern.“ Die Grenze der Tiefe hat also eine großzügige Vorgabe, die Island kann sie ändern, und sie gehört zur Schrittfunktion ([[PURE-32]]). Wie das Wort an der Island heißt und wo die Zahl steht, kommt mit den anderen Grenzen (die Empfehlung, zweiter Satz).

Liegt die Grenze über 10, ergibt `(tief 10)` 10; eine Zahl für die Vorgabe ist nicht entschieden. Das Modell hält an jeder Rekursion an:

```fuga clean open=recursion
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 10)
```
