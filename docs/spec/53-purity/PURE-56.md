---
type: rule
id: PURE-56
title: "Zwei Stellen an einem Körper melden beide"
status: decided
decisions:
  - "[[ADR-0098]]"
implementation: "kein eigener Code: [[PURE-19]] und [[PURE-27]] fragen denselben Körper je für sich nach seinen Stellen von Zustand ([[PURE-10]]) und melden je für sich"
---
# PURE-56 Zwei Stellen an einem Körper melden beide

> Ist ein Körper zwei Stellen zugleich, bekommt jede ihren Befund.

Der Satz aus [[ADR-0098]]. Eine Stelle ist ein Ort, an dem Reinheit verlangt ist, mit ihrem Code ([[PURE-08]], [[PURE-35]]). Liegt eine Stelle in einer anderen, wie ein `fn` im Startwert, bekommt jede ihren Befund ([[PURE-09]]). Der Körper eines rekursiven Operators, der `:pure` zusagt, liegt in keiner anderen Stelle; er ist zwei zugleich, einer unter `:pure` ([[PURE-19]]) und der eines rekursiven Operators ([[PURE-27]]). Dass dann beide melden, sagte kein Satz, und der Satz stand hier als Auslegung, bis [[ADR-0098]] ihn entschied; die andere Lesart war, dass ein Code den anderen verdrängt. Für den Delegate von `generate`, der zugleich ein `fn` ist, sagt [[RASTER-14]] dasselbe.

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
