---
type: rule
id: COLL-07
title: "Über eine Seq entsteht wieder eine Seq"
status: decided
source: "kern 5.2 Nr. 5 (E11)"
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus [[EACH-03]] und [[EACH-25]]; das Modell rechnet nur auf der CPU"
---
# COLL-07 Über eine `Seq` entsteht wieder eine `Seq`

> Über eine `Seq` entsteht wieder eine `Seq`; Zustand im Körper hängt am Index und geht nur auf der CPU.

kern 5.2 Nr. 5, wörtlich ([[ADR-0052]], Z15). Über `(range 3)` ist das Ergebnis wieder eine Folge, und der Zustand im Körper hängt am Index:

```fuga clean value=[0|1|2],[0|2|4],[0|3|6]
(for-each [i (range 3)]
  (let [n (+ (prev n 0) i)] n))
```

Ein `:key` über einer `Seq` ist ein Fehler ([[COLL-13]]). Das gilt auch für einen `for-each` über einen `for-each` über eine `Seq`, denn dessen Ergebnis ist wieder eine:

```fuga finding=E-SAMMLUNG-06@1
(for-each [b (for-each [i (range 3)] i) :key b]
  (prev b 0))
```

Auf der GPU ist Zustand über einer `Seq` ein Fehler. Die GPU gehört zum Paket Raster und GPU; das Modell rechnet nur auf der CPU.
