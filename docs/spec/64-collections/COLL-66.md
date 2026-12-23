---
type: rule
id: COLL-66
title: "Eine Länge, die der Text hinschreibt"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "fixed_length in [[64-collections]]; geprüft in [[COLL-54]], [[COLL-57]] und [[GPU-41]]."
---
# COLL-66 Eine Länge, die der Text hinschreibt

> Beim Übersetzen fest und bekannt ist die Länge einer Sammlung, wenn der Text sie hinschreibt: an einer Liste in eckigen Klammern oder aus `list` und an `(range n)` mit einer Zahl, auch über einen Namen, den ein `let` daran bindet.

Satz N1 ([[ADR-0129]]), Karte zu [[NR-54]]. Über einer festen Länge warnt `check` nicht, wenn der Körper Zustand hat ([[COLL-57]]):

```fuga clean value=[0|0|0],[1|2|3]
(for-each [x [1 2 3]] (prev x 0))
```

```fuga clean value=[0|0],[4|5]
(for-each [x (list 4 5)] (prev x 0))
```

```fuga clean value=[0|0],[1|2]
(let [xs [1 2]]
  (for-each [x xs] (prev x 0)))
```

Bekannt sind zwei Längen auch für den Hinweis bei verschiedenen ([[COLL-54]]):

```fuga finding=W-HINWEIS-05@2 value=[5|7]
(let [xs [5 6]]
  (for-each [x xs i (range 3)] (+ x i)))
```

Hinter `range` steht hier keine Zahl, sondern eine Rechnung, auch wenn sie immer 2 ergibt ([[COLL-68]]):

```fuga finding=W-ZUSTAND-02@1 value=[0|0],[0|1]
(for-each [i (range (+ 1 1))] (prev i 0))
```

Ebenso, wo hinter `range` ein Name steht, auch wenn ein `let` ihn an eine Zahl bindet. Der Name in der Regel ist der der Sammlung, nicht der der Zahl, wie bei der Schrittzahl einer Schleife im GPU-Körper ([[GPU-43]]):

```fuga finding=W-ZUSTAND-02@2 value=[0|0],[0|1]
(let [n 2]
  (for-each [i (range n)] (prev i 0)))
```
