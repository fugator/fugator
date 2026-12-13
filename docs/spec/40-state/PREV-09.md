---
type: rule
id: PREV-09
title: "Kein Operator mit Zustand im Startwert"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell leitet nicht ab, ob ein Operator Zustand hat, und hält an, wo ein Startwert einen defop aufruft, der Zustand haben kann (Kasten `derived` in [[52-defop]])"
---
# PREV-09 Kein Operator mit Zustand im Startwert

> Ein Startwert, der einen Operator mit Zustand aufruft, ist E-REIN-05: `(let [a (+ (prev a (zaehler)) 1)] a)`.

Der erste Satz von Z8 ([[ADR-0042]]); der zweite sagt, dass die Regel neben [[PREV-06]] steht. `kern.md` 4.2 Nr. 1 sagt: „Quellen sind erlaubt, Operatoren mit Zustand nicht (E6).“ Der Code ist der von [[PREV-06]], denn ein Code gilt je Stelle ([[PREV-10]]), und der Befund steht am Aufruf ([[PURE-10]]).

Mit `(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))` verlangt der Satz hier E-REIN-05 am Aufruf `(zaehler)` in Zeile 2. Das Modell hält an:

```fuga open=derived
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [a (+ (prev a (zaehler)) 1)]
  a)
```

Einen Operator ohne Zustand darf ein Startwert aufrufen, und das Modell rechnet ihn:

```fuga clean value=2,3,4,5
(defop d [(c Bool)] -> Int (if c 1 2))
(let [a (+ (prev a (d true)) 1)]
  a)
```
