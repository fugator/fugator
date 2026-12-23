---
type: rule
id: RASTER-92
title: "Wann zwei Typen von Rastern gleich sind"
status: decided
decisions:
  - "[[ADR-0111]]"
implementation: "`joined` in [[54-types]] vergleicht den Kopf und den Typ dahinter; eine Größe steht in keinem von beiden."
---
# RASTER-92 Wann zwei Typen von Rastern gleich sind

> Zwei Typen von Rastern sind gleich, wenn ihre Dimension und ihr Texel-Typ gleich sind; die Größe gehört nicht zum Typ.

Satz N10 zu Punkt W1 ([[ADR-0111]], ohne Karte). Die Größe prüfen [[RASTER-21]] bis [[RASTER-24]]; `27-bloom` sagt dasselbe: „Der Typ ist gleich, die Groesse nicht: zulaessig, weil Groesse nicht im Typ steht“.

```fuga clean value=1x1[2.0] size=2x1
(if false (generate (rel 1.0) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 2.0)))
```

```fuga finding=E-TYP-09@1 size=2x1
(if true (generate (rel 1.0) (fn [p] 1.0)) (generate (vox 2 1 1) (fn [p] 1.0)))
```

```fuga finding=E-TYP-09@1 size=2x1
(if true (generate (rel 1.0) (fn [p] 1.0)) (generate (rel 1.0) (fn [p] (rgb 1.0 0.0 0.0))))
```

So an jeder Stelle, an der zwei Typen gleich sein müssen: in den Zweigen eines `if` und eines `match` ([[TYPE-04]]), unter den Elementen einer Liste und zwischen dem Startwert eines `prev` und seiner Zelle ([[PREV-12]]). Ein Raster ist dort auch einem Wert der CPU nicht gleich:

```fuga finding=E-TYP-09@1 size=2x1
(if true 2.0 (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga finding=E-TYP-09@2 size=2x1
(defenum Stufe (Hoch) (Tief))
(match (Hoch) ((Hoch) (generate (rel 1.0) (fn [p] 1.0))) ((Tief) 2.0))
```

```fuga finding=E-TYP-09@1 size=2x1
[(generate (rel 1.0) (fn [p] 1.0)) 1.0]
```

```fuga finding=E-TYP-05@1 size=2x1
(let [s (+ (prev s 0.0) (generate (rel 1.0) (fn [p] 1.0)))] s)
```

Mit einem Bild als Startwert geht die Zelle (Folgerung Z3):

```fuga clean value=2x1[0.25;0.75],2x1[0.5;1.5],2x1[0.75;2.25] size=2x1 ticks=3
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      s (+ (prev s (fill (size-of a) 0.0)) a)]
  s)
```

Auch wo erst ein Aufruf zeigt, was dort steht:

```fuga finding=E-TYP-09@3 size=2x1
(let [f (fn [k] (generate (rel 1.0) (fn [p] k)))
      r (f 1.0)]
  (if true r 1.0))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [f (fn [x] [x 1.0])]
  (count (f (generate (rel 1.0) (fn [p] 1.0)))))
```

Der Typ wird gemeinsam bestimmt, auch der der Texel: Eine Zahl ohne Punkt ist neben einem Raster aus `Float` eine `Float` (Folgerung Z2, [[TYPE-01]], [[TYPE-02]]):

```fuga clean value=2x1[1.0;1.0] size=2x1
(if true (generate (rel 1.0) (fn [p] 1)) (generate (rel 1.0) (fn [p] 1.5)))
```

```fuga clean value=2x1[0.0;0.0] size=2x1
(if true (fill (rel 1.0) 0) (generate (rel 1.0) (fn [p] p.uv.x)))
```

```fuga clean value=[2x1[1.0;1.0]|2x1[1.5;1.5]] size=2x1
(append [(generate (rel 1.0) (fn [p] 1))] [(generate (rel 1.0) (fn [p] 1.5))])
```

```fuga finding=E-TYP-09@1 size=2x1
(append [1.0] [(generate (rel 1.0) (fn [p] 1.0))])
```
