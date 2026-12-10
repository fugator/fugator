---
type: rule
id: PURE-09
title: "Liegt eine Stelle in einer anderen, bekommt jede ihren Befund"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "für einen `fn` im Startwert schon im Modell: [[FN-02]] und [[PREV-06]] melden jeder für sich. Für `:pure`, Methoden und Rekursion noch nicht (Kästen `options` und `recursion` in [[52-defop]], `methods` in [[53-purity]])"
---
# PURE-09 Liegt eine Stelle in einer anderen, bekommt jede ihren Befund

> Liegt eine Stelle in einer anderen, bekommt jede ihren Befund, wie ADR-0032 (Folgen) es für einen `fn` im Startwert festhält: E-REIN-05 und E-REIN-01.

Der erste Satz im achten Punkt der Liste zu P1 ([[ADR-0042]]). Der zweite nennt die anderen Fälle: „Ebenso ein `fn` unter `:pure`, in einer Methode oder in einem rekursiven Operator.“ Eine Stelle ist ein Ort, an dem Reinheit verlangt ist, mit ihrem Code ([[PURE-08]]).

Ein `fn` im Startwert legt eine Zelle auf seinen Parameter an: Der Startwert bekommt E-REIN-05, der `fn` E-REIN-01. Das Modell meldet beide:

```fuga finding=E-REIN-01@1,E-REIN-05@1
(let [a (prev a (let [f (fn [x] (prev x 0))] (f 1)))]
  a)
```

Unter `:pure` verlangt der Satz E-REIN-06 für den Körper und E-REIN-01 für den `fn`, beide in Zeile 1. Das Modell hält an jedem `defop` mit einer Angabe an:

```fuga open=options
(defop p [(x Int)] -> Int :pure (let [f (fn [y] (prev y 0))] (f x)))
(p 1)
```
