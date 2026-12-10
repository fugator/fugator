---
type: rule
id: EFFECT-16
title: "Wirkungen im Körper eines for-each"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keine Wirkung (Kasten `library` in [[20-expressions]]), und ein Beispiel hält ihre Folge noch nicht fest (Kasten `effect-sequence` in [[62-effects]])"
---
# EFFECT-16 Wirkungen im Körper eines `for-each`

> Die Wirkungen im Körper eines `for-each` folgen der Reihenfolge seiner Elemente.

Aus P5 ([[ADR-0041]]), als Satz N12: "die Elemente eines `for-each` in der Reihenfolge der Sammlung, bei Maps in der Reihenfolge, die NM festlegt". Welche Reihenfolge die Einträge einer Map haben, ist offen (NM, N31.5).

Nach dem Satz sendet der Tick 1, 2 und 3 an `p`, in dieser Folge. Das Modell hält heute an `for-each` an:

```fuga clean open=library
(for-each [x [1 2 3]]
  (send x -> p))
```
