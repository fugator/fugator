---
type: rule
id: COLL-72
title: "sum über eine leere Sammlung von Vektoren oder Farben"
status: proposed
decisions:
  - "[[ADR-0136]]"
implementation: "`SUMMED` in [[64-collections]] und [[73-library]], `eval_sum` in [[COLL-52]]"
---
# COLL-72 `sum` über eine leere Sammlung von Vektoren oder Farben

> Über eine leere Sammlung von Vektoren oder Farben ergibt `sum` den Wert, bei dem jede Komponente und jeder Kanal 0 ist.

Satz 2 von [[ADR-0136]]. [[COLL-50]] sagt, dass `sum` über eine leere Sammlung 0 ergibt, und stammt aus der Zeit, als `sum` nur Zahlen nahm. Dieser Satz sagt, welcher Wert bei Vektoren und Farben die 0 ist.

```fuga clean value=[0.0|0.0]
(let [s (sum (list Vec2))]
  [s.x s.y])
```

```fuga clean value=[0|0|0]
(let [s (sum (list IVec3))]
  [s.x s.y s.z])
```

Auch der Kanal `a` ist 0. Die Summe über keine Farbe ist also durchsichtig und nicht das deckende Schwarz `(rgb 0 0 0)`:

```fuga clean value=[0.0|0.0|0.0|0.0]
(let [c (sum (list Color))]
  [c.r c.g c.b c.a])
```

```fuga clean value=true
(= (sum (list Color)) (rgba 0 0 0 0))
```

Auch an den Feldern von `p` ([[RASTER-10]]) steht fest, welche Null es ist:

```fuga clean value=2x1[0.0;0.0] size=2x1
(generate (rel 1.0) (fn [p] (sum (for-each [i (range 0)] p.uv.x))))
```

```fuga clean value=2x1[0;0] size=2x1
(generate (rel 1.0) (fn [p] (sum (for-each [i (range 0)] p.px.x))))
```

Über einen leeren Pool auf der GPU liegt die Null dort ([[GPU-61]]):

```fuga clean value=gpu[0.0]
(sum (pool Float :capacity 4 :domain :gpu))
```

Den Typ eines Ports kennt der Prüfer ([[PORT-17]]), und die Null ist eine dieses Typs:

```fuga clean value=0.0
(defisland a :tick 60 :out [(n Float :init 2.0)] (send 2.0 -> n))
(sum (filter [(port a n)] (fn [x] (< x 1.0))))
```

`mean` hat über eine leere Sammlung seinen Wert von `:else` ([[COLL-49]]):

```fuga clean value=[9.0|9.0]
(let [m (mean (list Vec2) :else (vec2 9 9))]
  [m.x m.y])
```
