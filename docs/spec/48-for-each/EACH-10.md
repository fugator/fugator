---
type: rule
id: EACH-10
title: "Kürzeste Länge ohne :wrap, die erste mit :wrap"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus [[EACH-06]] und [[EACH-07]]"
---
# EACH-10 Kürzeste Länge ohne `:wrap`, die erste mit `:wrap`

> Ohne `:wrap` läuft ein `for-each` über mehrere Sammlungen bis zur kürzesten; mit `:wrap true` bestimmt die erste die Länge, die weiteren werden im Kreis gelesen, und ist eine leer, ist das Ergebnis leer.

Der zweite Satz von Z7 ([[ADR-0052]]). Er sagt mit den Worten des Pakets, was [[EACH-06]] und [[EACH-07]] aus E2 und kern 5.2 Nr. 2 sagen, und nennt ausdrücklich „mehrere Sammlungen“; welche nebeneinander stehen dürfen, sagt [[COLL-21]].

```fuga finding=W-HINWEIS-05@1 value=[2|4]
(for-each [x [1 2 3] y [1 2]] (+ x y))
```

```fuga clean value=[1|2|1|2|1]
(for-each [i (range 5) c [1 2] :wrap true] c)
```

```fuga clean value=[]
(for-each [i (range 3) c (list Int) :wrap true] c)
```
