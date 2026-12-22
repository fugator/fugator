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

Satz 2 von [[ADR-0136]]; über Zahlen sagt es [[COLL-50]].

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

Sieht der Prüfer den Typ der Elemente nicht, wie bei `p` in [[67-rasters]], steht nicht fest, welche Null es ist, und das Modell hält an:

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (sum (for-each [i (range 0)] p.uv.x))))
```

`mean` hat über eine leere Sammlung seinen Wert von `:else` ([[COLL-49]]):

```fuga clean value=[9.0|9.0]
(let [m (mean (list Vec2) :else (vec2 9 9))]
  [m.x m.y])
```
