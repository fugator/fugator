---
type: rule
id: PURE-26
title: "Reine Rekursion ist erlaubt, auch wenn sie liest"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an jeder Rekursion an (Kasten `recursion` in [[52-defop]])"
---
# PURE-26 Reine Rekursion ist erlaubt, auch wenn sie liest

> Ist er rein, ist das erlaubt, auch wenn er liest: `(defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))` ergibt `(hoch 3)` = 8.

Der zweite Satz von Z12 ([[ADR-0042]]); „er“ ist ein rekursiver Operator ([[PURE-25]]). `kern.md` 3 Nr. 6: „Rekursion ist nur reinen Operatoren auf der CPU erlaubt“; rein heißt ohne Zustand und ohne Wirkung ([[PURE-05]]), Lesen ist erlaubt. G12 der Probe ruft `hoch` unter `:pure` auf.

Der Satz verlangt 8. Das Modell hält an jeder Rekursion an:

```fuga clean open=recursion
(defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))
(hoch 3)
```

`schritte` liest `tick-dt` und ist rein, also erlaubt:

```fuga clean open=recursion
(defop schritte [(n Int)] -> Float (if (< n 1) 0.0 (+ tick-dt (schritte (- n 1)))))
(schritte 3)
```
