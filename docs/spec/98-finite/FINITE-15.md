---
type: rule
id: FINITE-15
title: "Ein Startwert, der nicht endlich ist"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "kein eigener Code: `refilled_guarded` in [[FINITE-13]] nimmt den Startwert an wie die Zelle einen Wert, und `neutral_rest` in [[FINITE-14]] gibt den neutralen"
---
# FINITE-15 Ein Startwert, der nicht endlich ist

> Ist der Startwert einer Zelle nicht endlich, gilt stattdessen der neutrale Wert des Typs; bei einem Wert aus mehreren Teilen gilt das je Teil.

Satz N6 zu W2 ([[ADR-0162]]), bis zum Semikolon wörtlich aus der Präzisierung zu `ne-abschluss.md` 6.5:

```fuga clean value=1.0,2.0,3.0
(let [x (+ (prev x (/ 1.0 0.0)) 1.0)] x)
```

Ein Vektor gilt als Ganzes, eine Liste je Element:

```fuga clean value=[0.0|0.0],[1.0|1.0]
(let [v (vec2 1.0 1.0)
      d (prev v (vec2 3.0 (/ 1.0 0.0)))]
  [d.x d.y])
```

```fuga clean value=[5.0|0.0],[1.0|1.0]
(let [xs [1.0 1.0]] (prev xs [5.0 (/ 1.0 0.0)]))
```

Ein `readback` ebenso; später liest es, was die Zelle hält:

```fuga clean value=0.0,1.0,1.0,3.0,4.0 size=1x1
(let [t (+ (prev t 0) 1)
      f (float t)
      g (generate (rel 1.0) (fn [p] (if (= t 2) (/ 1.0 0.0) f)))]
  (readback (sum g) (/ 0.0 0.0)))
```

Wer den Startwert unendlich haben will, etwa für „noch kein Treffer“, nimmt `Option`, eine große Zahl oder `:nan-guard false` ([[ISLAND-43]]).
