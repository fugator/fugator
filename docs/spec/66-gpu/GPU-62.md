---
type: rule
id: GPU-62
title: "Eine Sammlung der CPU füllt einen GPU-Pool wie auf der CPU"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "append in [[COLL-22]]: an einen Pool auf der GPU wie an einen auf der CPU; die Warnung zeigt das Modell nicht (Kasten warnings in [[20-expressions]])."
---
# GPU-62 Eine Sammlung der CPU füllt einen GPU-Pool wie auf der CPU

> Eine Sammlung der CPU, die an einen GPU-Pool angehängt wird, geht als Upload auf die GPU und füllt dort die niedrigsten freien Plätze wie auf der CPU; was nicht mehr passt, verfällt mit einer Warnung.

Folgerung Z14 ([[ADR-0058]]). Das Beispiel zu Z14: Der Pool auf der GPU hat nach `filter` die Plätze 0 und 2 belegt; die `Seq` der CPU füllt 1 und 3, und die dritte 9 verfällt mit einer Warnung:

```fuga clean value=gpu<0|9|2|9>
(append (filter (pool Int :capacity 4 :init (fn [i] i)) (fn [x] (= (mod x 2) 0))) (for-each [i (range 3)] 9))
```

```fuga clean value=<0|9|2|9>
(append (filter (pool Int :capacity 4 :domain :cpu :init (fn [i] i)) (fn [x] (= (mod x 2) 0))) (for-each [i (range 3)] 9))
```
