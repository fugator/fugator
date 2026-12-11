---
type: rule
id: COLL-08
title: "Wo eine Seq gespeichert wird"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus dem Gerüst: Eine `Seq` ist im Modell eine Liste, auch in einer Zelle; dass sie dort keine Folge mehr ist, liest der Prüfer am `prev` (`collection_kind` in [[64-collections]])"
---
# COLL-08 Wo eine `Seq` gespeichert wird

> Eine `Seq` wird erst gespeichert, wo sie in einem `prev`, einem `send` oder einem Feld landet.

Der erste Satz von Z10 ([[ADR-0052]]). Wo die Folge gespeichert wird, wird sie zur Liste, auf der CPU von selbst (kern 5.1). Die Zelle hält sie von Tick zu Tick:

```fuga clean value=[0|1|2|3],[0|1|2|3],[0|1|2|3]
(let [xs (prev xs (range 4))]
  xs)
```

Darum darf ein `for-each` über die gespeicherte Liste einen `:key` tragen, über die Folge selbst nicht ([[COLL-13]]):

```fuga clean value=[9|9|9],[0|1|2]
(let [xs (prev xs (range 3))]
  (for-each [x xs :key x] (prev x 9)))
```

Felder kennt das Modell nicht (Kasten `records` in [[56-records]]); an einem `send` hält es am Ziel an ([[62-effects]]).
