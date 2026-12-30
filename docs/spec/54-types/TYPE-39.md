---
type: rule
id: TYPE-39
title: "Eine Zahl, deren Typ ein Loch offen lässt, im Lauf"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`floats_there` in [[54-types]]"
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

Zahlen, die einen Typ haben ([[TYPE-02]]), haben auch hier einen: Ist eine davon zu groß, sind es alle ein `Float`. Mit `1.5` im Loch kommt dasselbe heraus:

```fuga clean value=-3000000000.0 unfinished=3
(let [k 2
      m (- k 3000000000)
      a (+ k _)]
  m)
```

```fuga clean value=-3000000000.0
(let [k 2
      m (- k 3000000000)
      a (+ k 1.5)]
  m)
```

```fuga clean value=[3000000000.0|1.0] unfinished=2
(let [k 3000000000
      a (+ k _)]
  [k 1])
```

Eine Zahl, die mit keiner solchen einen Typ hat, bleibt ein `Int`:

```fuga clean value=0 unfinished=3
(let [n -3000000000
      b 3
      a _]
  (if (< n 0) (/ b 4) 1))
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

Auch ohne Namen steht eine Zahl so neben einem Loch, hier im anderen Zweig eines `if`, dessen Typ das Loch offen lässt; dann ist jede Zahl dieses Typs ein `Float`, auch die in `(/ 7 2)`:

```fuga clean value=6000000000.0 unfinished=2
(if true (+ 3000000000 3000000000)
  (sum _))
```

```fuga clean value=3.5 unfinished=1
(if true (/ 7 2) (if false 3000000000 (sum _)))
```

Auch eine Zelle hat den Typ ihres Startwerts ([[PREV-07]]), und was der `prev` in sie schreibt, hat ihn auch:

```fuga clean value=3000000000.0,8.0,8.0 unfinished=1
(let [a 3000000000 b 7 h (+ a _)] (+ 1 (prev b a)))
```

Ebenso, wo der Startwert selbst am Loch hängt und erst ein Gebrauch der Zelle sagt, was in ihr steht. Hier ist `x` ein `Float`, also auch `a`:

```fuga clean value=_,3.5,3.5 unfinished=2
(let [a 7
      b _
      x (prev a b)]
  (/ x 2.0))
```

```fuga clean value=_,3000000000.0 unfinished=1
(let [a 1 b _] (+ (prev a b) 3000000000))
```

Kommt die große Zahl erst mit einem Swap dazu, ändert sich damit der Typ der Zelle ([[SWAP-11]]):

```fuga clean open=shapes unfinished=1,3 ticks=4
(let [a 1 b (+ (prev b a) 1) h (+ a _)] b)
;; === swap 3
(let [a 1 b (+ (prev b a) 1) h (+ a _) k (+ a 3000000000)] b)
```

Weil eine solche Zahl als `Int` ein Fehler wäre, ist sie ein `Float`, was im Loch auch steht. Was mit dem `Float` falsch ist, ist also bei jedem Ausdruck im Loch falsch und ein Befund ([[TYPE-35]]); hier ist ein `Float` kein Schlüssel ([[DATA-08]]):

```fuga finding=E-TYP-02@3 unfinished=2
(let [n 3000000000
      a (+ n _)]
  {n 1})
```

Der Befund steht, wo er auch ohne das Loch steht ([[TYPE-24]]). Was der `prev` in die Zelle schreibt, ist ein `Float`, und ihr Startwert ein `Int`:

```fuga finding=E-TYP-05@4 unfinished=1
(let [a (* _ 1.5)
      b (if true a 0)
      c (/ a 1)]
  (prev a 2))
```

```fuga finding=E-TYP-05@4
(let [a (* 2.0 1.5)
      b (if true a 0)
      c (/ a 1)]
  (prev a 2))
```

An eine Zahl, die kein Loch erreicht, kommt auch kein `Float`; dort bleibt es der Fehler, der es ist:

```fuga finding=E-TYP-09@2 unfinished=1
(let [a _]
  3000000000)
```
