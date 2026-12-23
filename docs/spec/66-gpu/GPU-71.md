---
type: rule
id: GPU-71
title: "readback eines Pools gibt eine Liste"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "`back` in [[GPU-51]] liest die Elemente, `type_readback` in [[66-gpu]] kennt den Typ der Liste und den des Startwerts."
---
# GPU-71 readback eines Pools gibt eine Liste

> `readback` eines Pools auf der GPU gibt die Liste seiner lebenden Elemente in der Reihenfolge ihrer Plätze.

Satz N3 ([[ADR-0129]]), Karte zu [[NR-78]]. Lebend sind die Elemente der belegten Plätze, die auch ein Aggregat nimmt ([[GPU-61]]). Belegt sind hier die Plätze 0 (1.0) und 2 (2.5) von vieren; im ersten Tick gilt der Startwert, danach kommt der Pool des Ticks davor ([[GPU-57]]):

```fuga finding=W-HINWEIS-11@3 value=[],[1.0|2.5]
(let [ps (filter (pool Float :capacity 4 :init (fn [i] (if (= i 0) 1.0 (if (= i 2) 2.5 0.0))))
                 (fn [x] (< 0.5 x)))]
  (readback ps []))
```

Die Liste rechnet auf der CPU wie jede andere, und ihre Länge folgt der Zahl der lebenden Elemente:

```fuga finding=W-HINWEIS-11@3 value=0.0,3.5
(let [ps (filter (pool Float :capacity 4 :init (fn [i] (if (= i 0) 1.0 (if (= i 2) 2.5 0.0))))
                 (fn [x] (< 0.5 x)))]
  (sum (readback ps (list Float))))
```

Die Reihenfolge ist die der Plätze, nicht die der Belegung. Der Ring hat drei Plätze, von Anfang an belegt, und die 7 belegt den Platz des ältesten neu, den ersten:

```fuga finding=W-HINWEIS-11@2 value=[],[7|1|2]
(let [ps (append (pool Int :capacity 3 :overflow :ring :init (fn [i] i)) [7])]
  (readback ps []))
```

Auch ein Pool aus Records kommt so zurück, und `:delay k` zählt wie bei jedem `readback` ([[GPU-55]]):

```fuga finding=W-HINWEIS-11@3 value=0.0,0.0,3.0
(defrecord Teil (x Float) (alter Float))
(let [ps (pool Teil :capacity 2 :init (fn [i] (Teil :x 1.5 :alter 0.0)))
      ts (readback ps [] :delay 2)]
  (sum (for-each [t ts] t.x)))
```

Der Startwert ist eine Liste desselben Typs. Eine Zahl ist keine Sammlung ([[COLL-27]]), und eine andere Liste ist `E-TYP-09`, denn den Typ legt der Startwert allein fest ([[PREV-07]]):

```fuga finding=E-TYP-07@1,W-HINWEIS-11@1
(readback (pool Float :capacity 2) 0.0)
```

```fuga finding=E-TYP-09@1,W-HINWEIS-11@1
(readback (pool Float :capacity 2) [1])
```

Auf einen Pool, den der Text erst danach bindet, blickt es zurück wie `prev` ([[GPU-49]]):

```fuga finding=W-HINWEIS-11@1 value=[],[1.0|1.0]
(let [xs (readback ps [])
      ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  xs)
```

```fuga finding=E-TYP-09@1,W-HINWEIS-11@1
(let [xs (readback ps [1])
      ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  xs)
```

Ein Pool auf der CPU liegt nicht auf der GPU; als Sammlung, wo ein Wert der GPU stehen soll, ist er `E-TYP-06` ([[TYPE-24]]). Einen Pool, den ein Aufruf gibt, liest `readback` wie jeden:

```fuga finding=E-TYP-06@1
(readback (pool Float :capacity 2 :domain :cpu) [])
```

```fuga finding=W-HINWEIS-11@3 value=[],[0.0|0.0]
(let [ps (pool Float :capacity 2 :init (fn [i] 0.0))
      f (fn [] ps)]
  (readback (f) []))
```
