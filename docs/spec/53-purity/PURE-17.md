---
type: rule
id: PURE-17
title: ":pure wird am Körper geprüft"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an jedem `defop` mit einer Angabe an (Kasten `options` in [[52-defop]])"
---
# PURE-17 `:pure` wird am Körper geprüft

> Geprüft wird am Körper, durch Aufrufe hindurch, auch wenn niemand den Operator aufruft.

Der zweite Satz von Z10 ([[ADR-0042]]). `kern.md` 3 Nr. 2: „`:pure` und `:gpu` am `defop` sind freiwillige, geprüfte Zusagen“; der Fehler steht in der Definition ([[PURE-20]]), und über einen Aufruf gilt derselbe Code ([[PURE-08]]).

Niemand ruft `traege` auf, und trotzdem verlangt der Satz E-REIN-06 in Zeile 3. Das Modell hält an:

```fuga open=options
(defop traege [(x Int)] -> Int
  :pure
  (let [y (+ (prev y 0) x)]
    y))
```

Durch einen Aufruf: `p` sagt `:pure` zu und ruft `zaehler` auf, der Zustand hat. Der Satz verlangt E-REIN-06 am Aufruf `(zaehler)` in Zeile 2:

```fuga open=options
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop p [] -> Int :pure (zaehler))
```
