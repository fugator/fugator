---
type: rule
id: RASTER-09
title: "generate ist die Grundform"
status: decided
source: "E9 Regel 6"
decisions:
  - "[[ADR-0058]]"
implementation: "`eval_generate` in [[RASTER-04]]; den Typ von `p` und den der Texel sagt [[RASTER-82]]."
---
# RASTER-09 generate ist die Grundform

> `generate` ist die Grundform: `(generate größe (fn [p] …))`, Delegate rein, `p` mit `.px`, `.uv`/`.uvw`, `.size`.

Der Satz aus E9 Regel 6, wörtlich ([[ADR-0058]], Z1.25). Der Delegate bekommt für jeden Texel `p` ([[RASTER-10]], [[RASTER-11]]) und gibt den Texel:

```fuga clean value=2x1[0.25;0.75] size=2x1
(generate (rel 1.0) (fn [p] p.uv.x))
```

Dass der Delegate rein ist, sagt [[RASTER-14]]. Was ein Texel sein darf, sagt [[RASTER-90]]; ein Wert auf der GPU gilt dabei als sein einer Texel ([[GPU-12]]). Ein Vektor ist einer, ein Raster nicht:

```pycon
>>> print(show_value(run_ticks(read('(generate (rel 1.0) (fn [p] p.uv))'), 1, (2, 1))[0][0]))
2x1[(0.25 0.5);(0.75 0.5)]
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (generate (rel 1.0) (fn [p] a)))
```

Ein `Int` an einem Texel und ein `Float` an einem anderen gibt der Delegate nicht: Die Zweige eines `if` haben einen Typ ([[IF-01]], [[TYPE-04]]), und die `1` ist dort ein `Float` ([[NUM-08]]):

```fuga clean value=2x1[1.0;2.0] size=2x1
(generate (rel 1.0) (fn [p] (if (< p.px.x 1) 1 2.0)))
```
