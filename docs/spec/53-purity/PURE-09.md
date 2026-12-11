---
type: rule
id: PURE-09
title: "Liegt eine Stelle in einer anderen, bekommt jede ihren Befund"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "keine eigene: Jede Stelle hat ihre Regel, und jede meldet für sich ([[FN-02]], [[FN-12]], [[FN-13]], [[PREV-06]], [[PREV-09]], [[EVERY-03]], [[ENTER-09]], [[DEFOP-18]], [[PURE-19]], [[PURE-27]]); Methoden kennt das Modell nicht ([[PURE-33]]). Liegen zwei Stellen derselben Art ineinander, hält es an der Frage [[NR-72]] an"
---
# PURE-09 Liegt eine Stelle in einer anderen, bekommt jede ihren Befund

> Liegt eine Stelle in einer anderen, bekommt jede ihren Befund, wie ADR-0032 (Folgen) es für einen `fn` im Startwert festhält: E-REIN-05 und E-REIN-01.

Der erste Satz im achten Punkt der Liste zu P1 ([[ADR-0042]]). Der zweite, [[PURE-33]], nennt die anderen Fälle: einen `fn` unter `:pure`, in einer Methode und in einem rekursiven Operator. Eine Stelle ist ein Ort, an dem Reinheit verlangt ist, mit ihrem Code ([[PURE-08]]).

Ein `fn` im Startwert legt eine Zelle auf seinen Parameter an: Der Startwert bekommt E-REIN-05, der `fn` E-REIN-01. Das Modell meldet beide:

```fuga finding=E-REIN-01@1,E-REIN-05@1
(let [a (prev a (let [f (fn [x] (prev x 0))] (f 1)))]
  a)
```

Ob auch zwei Stellen derselben Art, ein `fn` in einem `fn` oder ein Startwert in einem Startwert, je ihren Befund bekommen, fragt [[NR-72]].
