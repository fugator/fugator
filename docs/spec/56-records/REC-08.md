---
type: rule
id: REC-08
title: "Records sind nominal"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`Con` in [[54-types]]: ein Typ ist sein Name; `unify` vergleicht Namen"
---
# REC-08 Records sind nominal

> Zwei Records oder zwei Enums mit verschiedenen Namen sind verschiedene Typen, auch wenn ihre Felder und Fälle gleich sind.

N7 zu P3 ([[ADR-0063]]). `kern.md` 1.4 sagt von Deklarationen: „der Kopf ist der Record-Typ“; ein Record heißt wie sein Typ. Ein `B`, wo ein `A` erwartet wird, ist `E-TYP-09` ([[TYPE-04]]):

```fuga finding=E-TYP-09@4
(defrecord A (x Float))
(defrecord B (x Float))
(defop lies [(a A)] -> Float a.x)
(lies (B :x 0.5))
```

Mit einem `A` ist der Wert 0.5:

```fuga clean value=0.5
(defrecord A (x Float))
(defrecord B (x Float))
(defop lies [(a A)] -> Float a.x)
(lies (A :x 0.5))
```

Ebenso zwei Enums mit gleichen Fällen in verschiedenen Namen; die Fälle heißen dort verschieden, denn gleiche Fälle in zwei Enums gehören zum Namensraum ([[REC-14]]):

```fuga finding=E-TYP-09@4
(defenum A (Ein) (Aus))
(defenum B (An) (Ab))
(defop schalte [(a A)] -> Int 1)
(schalte (An))
```
