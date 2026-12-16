---
type: rule
id: COLL-08
title: "Wo eine Seq gespeichert wird"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus dem Gerüst: Eine `Seq` ist im Modell eine Liste, auch in einer Zelle; dass sie dort keine Folge mehr ist, liest der Prüfer am `prev` (`kinds_of` in [[64-collections]]) und am Feld (`kind_by_type` dort)"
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

Ebenso in einem Feld ([[56-records]]): Über das Feld darf ein `for-each` einen `:key` tragen, auch wo das Programm eine `Seq` bildet. An einem `send` hält das Modell am Ziel an ([[62-effects]]).

```fuga clean value=[9|9|9],[0|1|2]
(defrecord Reihe (xs (List Int)))
(let [r (Reihe :xs (range 3))]
  (for-each [x r.xs :key x] (prev x 9)))
```
