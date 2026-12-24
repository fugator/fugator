---
type: rule
id: COLL-68
title: "Jede andere Länge steht nicht fest"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "fixed_length in [[64-collections]]; geprüft in [[COLL-54]], [[COLL-57]] und [[GPU-41]]."
---
# COLL-68 Jede andere Länge steht nicht fest

> Jede andere Länge steht beim Übersetzen nicht fest und ist dort nicht bekannt.

Satz N10 ([[ADR-0129]]), Karte zu [[NR-54]]. Er grenzt [[COLL-66]] und [[COLL-67]] ab: Was der Compiler ausrechnen könnte, zählt nicht, etwa die Länge nach einem `append` oder an einem `if`, dessen Zweige gleich lang sind. Hat der Körper Zustand, warnt `check` ([[COLL-57]]):

```fuga finding=W-ZUSTAND-02@1 value=[0|0],[1|2]
(for-each [x (append [1] [2])] (prev x 0))
```

```fuga finding=W-ZUSTAND-02@1 value=[0|0],[1|2]
(for-each [x (if true [1 2] [3 4])] (prev x 0))
```

An einem Parameter zeigt der Text keine Länge, auch wenn der Aufruf eine Liste mit fester Länge übergibt:

```fuga finding=W-ZUSTAND-02@1 value=[0|0],[1|2]
(defop f [(xs (List Int))] -> (List Int) (for-each [x xs] (prev x 0)))
(f [1 2])
```

Nicht bekannt heißt auch: kein Hinweis bei verschiedenen Längen ([[COLL-54]]):

```fuga clean value=[2|4]
(for-each [x [1 2] y (append [1] [2 3])] (+ x y))
```
