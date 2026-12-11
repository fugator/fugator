---
type: rule
id: PURE-56
title: "Zwei Stellen an einem Körper melden beide"
status: interpretation
source: "Auslegung von „ein Code je Stelle“ in PURE-35 und von PURE-09 (ADR-0042, P1): PURE-09 sagt es für eine Stelle, die in einer anderen liegt, für einen Körper, der zwei Stellen zugleich ist, sagt es kein Satz"
implementation: "kein eigener Code: [[PURE-19]] und [[PURE-27]] fragen denselben Körper je für sich nach seinen Stellen von Zustand ([[PURE-10]]) und melden je für sich"
---
# PURE-56 Zwei Stellen an einem Körper melden beide

> Ist ein Körper zwei Stellen zugleich, bekommt jede ihren Befund.

Eine Auslegung. Eine Stelle ist ein Ort, an dem Reinheit verlangt ist, mit ihrem Code ([[PURE-08]], [[PURE-35]]). Liegt eine Stelle in einer anderen, wie ein `fn` im Startwert, bekommt jede ihren Befund ([[PURE-09]]). Der Körper eines rekursiven Operators, der `:pure` zusagt, liegt in keiner anderen Stelle; er ist zwei zugleich, einer unter `:pure` ([[PURE-19]]) und der eines rekursiven Operators ([[PURE-27]]). Dass dann beide melden, sagt kein Satz; die andere Lesart wäre, dass ein Code den anderen verdrängt.

Beide Befunde stehen an der Zelle in Zeile 2, E-REIN-06 und E-REKURSION-01:

```fuga finding=E-REIN-06@2,E-REKURSION-01@2
(defop f [(x Int)] -> Int :pure
  (+ (prev x 0) (f x)))
(f 1)
```

Ohne `:pure` ist der Körper nur eine Stelle, und nur die Rekursion meldet:

```fuga finding=E-REKURSION-01@2
(defop f [(x Int)] -> Int
  (+ (prev x 0) (f x)))
(f 1)
```
