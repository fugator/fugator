---
type: rule
id: TYPE-39
title: "Eine Zahl, deren Typ ein Loch offen lässt, im Lauf"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`value_at` in [[20-expressions]]"
---
# TYPE-39 Eine Zahl, deren Typ ein Loch offen lässt, im Lauf

> Lässt ein Loch offen, ob eine Zahl ohne Punkt ein `Int` oder ein `Float` ist, rechnet das Programm mit einem `Int`, und wo sie dafür zu groß ist, mit einem `Float`.

Satz K23 ([[ADR-0150]]). Ein Name, den ein Loch sieht, kann dort noch einen Typ bekommen ([[TYPE-35]]); was das Loch nicht braucht, läuft trotzdem ([[HOLE-01]]). Dafür braucht der Lauf einen Typ, und es ist der, den die Zahl auch ohne das Loch hätte ([[NUM-08]]):

```fuga clean value=0 unfinished=2
(let [n 1
      a _]
  (/ n 2))
```

Mit einem `Float` im Loch, das `n` braucht, wird daraus `0.5`:

```fuga clean value=0.5
(let [n 1
      a (+ n 0.5)]
  (/ n 2))
```

Eine Zahl, die für ein `Int` zu groß ist, macht nur noch ein `Float` richtig ([[NUM-12]]). Ein Loch lässt das offen, also gibt es keinen Befund, und der Lauf rechnet mit der Zahl, die dann dort steht:

```fuga clean value=3000000000.0 unfinished=2
(let [n 3000000000
      a _]
  n)
```

```fuga clean value=-3000000000.0 unfinished=2
(let [n -3000000000
      a _]
  n)
```

Die Grenzen selbst sind noch ein `Int`:

```fuga clean value=2147483647 unfinished=2
(let [n 2147483647
      a _]
  n)
```

```fuga clean value=-2147483648 unfinished=2
(let [n -2147483648
      a _]
  n)
```

An eine Zahl, die kein Loch erreicht, kommt auch kein `Float`; dort bleibt es der Fehler, der es ist:

```fuga finding=E-TYP-09@2 unfinished=1
(let [a _]
  3000000000)
```
