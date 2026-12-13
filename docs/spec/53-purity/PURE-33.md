---
type: rule
id: PURE-33
title: "Ebenso ein `fn` unter `:pure`, in einer Methode und in einem rekursiven Operator"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell kennt `:pure` nicht (Kasten `options` in [[52-defop]]), keine Methoden (Kasten `methods` in [[53-purity]]) und hält an jeder Rekursion an (Kasten `recursion` in [[52-defop]])"
---
# PURE-33 Ebenso ein `fn` unter `:pure`, in einer Methode und in einem rekursiven Operator

> Ebenso ein `fn` unter `:pure`, in einer Methode oder in einem rekursiven Operator.

Der zweite Satz im achten Punkt der Liste zu P1 ([[ADR-0042]]). „Ebenso“ zeigt auf den ersten Satz, [[PURE-09]]: „Liegt eine Stelle in einer anderen, bekommt jede ihren Befund, wie ADR-0032 (Folgen) es für einen `fn` im Startwert festhält: E-REIN-05 und E-REIN-01.“ Hat ein `fn` eigenen Zustand, bekommt er E-REIN-01 ([[FN-02]]), und die Stelle, in der er liegt, bekommt ihren eigenen Code ([[PURE-08]]): unter `:pure` E-REIN-06 ([[PURE-19]]), in einer Methode E-FREI-01 ([[PURE-21]]), in einem rekursiven Operator E-REKURSION-01 ([[PURE-27]]). Wo die Befunde stehen, sagen [[PURE-34]] und [[PURE-10]].

Unter `:pure` verlangt der Satz E-REIN-06 für den Körper und E-REIN-01 für den `fn`, beide in Zeile 2. Das Modell hält an jedem `defop` mit einer Angabe an:

```fuga open=options
(defop p [(x Int)] -> Int :pure
  (let [f (fn [y] (prev y 0))]
    (f x)))
(p 1)
```

In einer Methode verlangt er E-FREI-01 in der Instanz und E-REIN-01 für den `fn`, beide in Zeile 4. Das Modell kennt Interfaces nicht:

```fuga open=library
(definterface Glatt [t]
  (glatt [(x t)] -> t))
(instance Glatt Int
  (glatt [x] (let [f (fn [y] (prev y 0))] (f x))))
(glatt 1)
```

In einem rekursiven Operator: Der `fn` ruft `zaehler` auf, der Zustand hat, und der Satz verlangt E-REIN-01 für den `fn` am Aufruf `(zaehler)` in Zeile 3 ([[FN-13]]) und E-REKURSION-01 für `r`. Das Modell hält an, weil es nicht ableitet, ob ein Operator Zustand hat, und an der Rekursion von `r` (Kästen `derived` und `recursion` in [[52-defop]]):

```fuga open=derived
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop r [(n Int)] -> Int
  (let [f (fn [] (zaehler))]
    (if (< n 1) (f) (r (- n 1)))))
(r 2)
```
