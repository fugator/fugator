---
type: rule
id: COLL-67
title: "Ein for-each behält die feste Länge"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "fixed_length in [[64-collections]]; geprüft in [[COLL-54]], [[COLL-57]] und [[GPU-41]]."
---
# COLL-67 Ein `for-each` behält die feste Länge

> Steht die Länge jeder Sammlung eines `for-each` beim Übersetzen fest, steht auch die seines Ergebnisses fest: Es hat so viele Elemente, wie der `for-each` durchläuft.

Satz N2 ([[ADR-0129]]), Karte zu [[NR-54]]. Ein `for-each` gibt je Durchlauf ein Element ([[EACH-03]]):

```fuga clean value=[0|0|0],[1|2|3]
(for-each [x (for-each [y [1 2 3]] y)] (prev x 0))
```

```fuga finding=W-HINWEIS-05@1 value=[2|4]
(for-each [x [1 2] y (for-each [z [1 2 3]] z)] (+ x y))
```

Ein GPU-Körper liest sie wie eine Liste, die im Text steht ([[GPU-41]]), auch wenn der `for-each` die Zahlen nur weitergibt:

```fuga clean value=2x1[3.0;3.0] size=2x1
(let [hoehen (for-each [h [1.0 2.0]] h)]
  (generate (rel 1.0) (fn [p] (sum hoehen))))
```

In einer Kette aus `|>` steht derselbe `for-each` ([[DEFOP-31]]):

```fuga clean value=[0|0],[2|4]
(for-each [y (|> [1 2] (for-each [x] (* x 2)))] (prev y 0))
```

Über mehrere Sammlungen läuft er bis zur kürzesten ([[EACH-10]]). Der innere `for-each` hat hier zwei Elemente; der Hinweis in Zeile 2 gilt seinen zwei Sammlungen, und über `x` und `y` gibt es keinen:

```fuga finding=W-HINWEIS-05@2 value=[2|4]
(for-each [x [1 2]
           y (for-each [a [1 2] b [7 8 9]] a)]
  (+ x y))
```

Mit `:wrap true` bestimmt die erste Sammlung die Länge, und ist eine leer, ist es das Ergebnis auch:

```fuga clean value=[2|4|6]
(for-each [x [1 2 3]
           y (for-each [a [1 2 3] b [7 8] :wrap true] a)]
  (+ x y))
```

```fuga clean value=[]
(for-each [x (list Int)
           y (for-each [a [1 2 3] b (list Int) :wrap true] a)]
  (+ x y))
```

Ein `:key` ändert daran nichts:

```fuga clean value=[0|0],[0|0],[1|2]
(for-each [x (for-each [y [1 2] :key y] (prev y 0))] (prev x 0))
```

Steht die Länge einer seiner Sammlungen nicht fest, steht auch die des Ergebnisses nicht fest:

```fuga finding=W-ZUSTAND-02@2 value=[0],[5|0],[5|6]
(let [t (+ (prev t -1) 1)]
  (for-each [x (for-each [y (if (< t 1) [5] [5 6])] y)] (prev x 0)))
```
