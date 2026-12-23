---
type: rule
id: RASTER-54
title: "Die Aggregate"
status: decided
source: "E9 Regel 16"
decisions:
  - "[[ADR-0058]]"
implementation: "over_raster in [[RASTER-33]] und shows_raster in [[66-gpu]]."
---
# RASTER-54 Die Aggregate

> Aggregate heißen `sum`, `mean`, `count`, `any`, `all`, `min-of`, `max-of`.

Der Satz aus E9 Regel 16, wörtlich ([[ADR-0058]], Z1.41). Über `a`:

```fuga clean value=gpu[10.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (sum a))
```

```fuga clean value=gpu[true] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (any (< a 1.5)))
```

```fuga clean value=gpu[false] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (all (< a 1.5)))
```

```fuga clean value=gpu[1.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (min-of a :else 0.0))
```

```fuga clean value=gpu[4.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (max-of a :else 0.0))
```

```fuga clean value=gpu[4] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (count a))
```

In einem Volumen ebenso:

```fuga clean value=gpu[28]
(sum (generate (vox 2 2 2) (fn [p] (+ p.px.x (+ (* 2 p.px.y) (* 4 p.px.z))))))
```

Ein Aggregat über etwas, das der Text weder als Sammlung noch als Raster zeigt, sagen die Typen; das Modell hält an, wo es nicht weiß, ob `:else` Pflicht ist ([[COLL-46]]). Hier legt erst der Aufruf fest, worüber `mean` geht. Eine Liste hat einen Typ, und der Delegate ist ein Fehler; den Typ eines Rasters sieht der Prüfer dort nicht, und das Modell hält an:

```fuga finding=E-SAMMLUNG-07@1
(let [f (fn [xs] (mean xs (fn [x] x) :else 0))]
  (f [1 2]))
```

```fuga clean open=raster-signatures
(let [f (fn [xs] (mean xs (fn [x] x) :else 0))]
  (f (generate (vox 2 1 1) (fn [p] 0.5))))
```
