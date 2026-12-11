---
type: rule
id: PURE-33
title: "Ebenso ein `fn` unter `:pure`, in einer Methode und in einem rekursiven Operator"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code: [[FN-02]] und [[FN-13]] für den `fn`, [[PURE-19]] und [[PURE-27]] für die Stelle, in der er liegt; Methoden kennt das Modell nicht (Kasten `methods` in [[53-purity]])"
---
# PURE-33 Ebenso ein `fn` unter `:pure`, in einer Methode und in einem rekursiven Operator

> Ebenso ein `fn` unter `:pure`, in einer Methode oder in einem rekursiven Operator.

Der zweite Satz im achten Punkt der Liste zu P1 ([[ADR-0042]]). „Ebenso“ zeigt auf den ersten Satz, [[PURE-09]]: „Liegt eine Stelle in einer anderen, bekommt jede ihren Befund, wie ADR-0032 (Folgen) es für einen `fn` im Startwert festhält: E-REIN-05 und E-REIN-01.“ Hat ein `fn` eigenen Zustand, bekommt er E-REIN-01 ([[FN-02]]), und die Stelle, in der er liegt, bekommt ihren eigenen Code ([[PURE-08]]): unter `:pure` E-REIN-06 ([[PURE-19]]), in einer Methode E-FREI-01 ([[PURE-21]]), in einem rekursiven Operator E-REKURSION-01 ([[PURE-27]]). Wo die Befunde stehen, sagen [[PURE-34]] und [[PURE-10]].

Unter `:pure` verlangt der Satz E-REIN-06 für den Körper und E-REIN-01 für den `fn`, beide in Zeile 2:

```fuga finding=E-REIN-01@2,E-REIN-06@2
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

In einem rekursiven Operator: Der `fn` ruft `zaehler` auf, der Zustand hat, und der Satz verlangt E-REIN-01 für den `fn` am Aufruf `(zaehler)` in Zeile 3 ([[FN-13]]) und E-REKURSION-01 für `r`, am selben Aufruf ([[PURE-10]]). `r` hat damit Zustand und wird an zwei Stellen aufgerufen, eine davon in einem Zweig; dort hält das Modell an (Kasten `instances` in [[52-defop]]), und das Beispiel steht als Python-Sitzung:

```pycon
>>> facts = gather(read('''(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
... (defop r [(n Int)] -> Int
...   (let [f (fn [] (zaehler))]
...     (if (< n 1) (f) (r (- n 1)))))
... (r 2)'''))
>>> [(f.code, f.line) for f in stateful_call_in_fn(facts)], [(f.code, f.line) for f in state_in_recursion(facts)]
([('E-REIN-01', 3)], [('E-REKURSION-01', 3)])
```
