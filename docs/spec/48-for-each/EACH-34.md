---
type: rule
id: EACH-34
title: "Derselbe Operator in mehreren Zweigen sind mehrere Instanzen"
status: decided
source: "kern 4.5 Nr. 5 (S5, W01)"
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Mehrere Instanzen hat das Modell ([[DEFOP-03]]), die Warnung nicht (Kasten `instances` in [[52-defop]])"
---
# EACH-34 Derselbe Operator in mehreren Zweigen sind mehrere Instanzen

> Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen; `check` warnt.

Satz kern 4.5 Nr. 5, wörtlich ([[ADR-0052]], Z15); im Fehlerkorpus heißt die Warnung `W-ZUSTAND-01`. Jeder Aufruf hat seinen eigenen Zustand, und jedes Element eines `for-each` auch:

```fuga clean value=[1|1|1],[2|2|2]
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(for-each [x [1 2 3]] (zaehle))
```

Steht derselbe Operator in zwei Zweigen, hält das Modell an, weil es die Warnung nicht gibt:

```fuga clean open=instances
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(if true (zaehle) (zaehle))
```

Das Beispiel aus Z15 ist `(for-each [x xs] (if (> x 0.0) (smooth x 0.1) (smooth x 0.1)))` mit `W-ZUSTAND-01`. Seit [[ADR-0113]] kennt das Modell `smooth`, und auch hier hält es an, weil es die Warnung nicht gibt:

```fuga clean open=instances
(for-each [x [0.5 -0.5]]
  (if (< 0.0 x) (smooth x 0.1) (smooth x 0.1)))
```
