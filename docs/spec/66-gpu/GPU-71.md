---
type: rule
id: GPU-71
title: "Ein Körper hat die Typen seiner Aufrufe"
status: decided
decisions:
  - "[[ADR-0111]]"
implementation: "`sides` in [[54-types]] hält fest, wo ein `(GpuValue T)` auf ein `T` traf; `two_types` in [[GPU-70]] und `calls_on_top` in [[GPU-72]] fragen für jede solche Stelle, wo sie läuft."
---
# GPU-71 Ein Körper hat die Typen seiner Aufrufe

> Der Körper eines `defop` oder `fn` hat an jedem Aufruf die Typen der Stelle, an der dieser Aufruf läuft.

Satz N2 zu derselben Karte ([[ADR-0111]]). Derselbe `fn` nimmt auf oberster Ebene einen Wert auf der GPU und im GPU-Körper seinen Texel:

```fuga clean value=2x1[0.5;1.5] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      f (fn [x] (* x 2.0))]
  (generate (rel 1.0) (fn [p] (f (texel a p.px)))))
```

```fuga clean value=[gpu[1.0]|gpu[1.0]] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      f (fn [k] (* (texel a k) 2.0))]
  [(+ (f (ivec2 0 0)) 0.5) (mean (generate (rel 1.0) (fn [p] (f p.px))) :else 0.0)])
```

Eine Bedingung über einem Wert auf der GPU geht im GPU-Körper und ist auf oberster Ebene `E-LIFT-01` ([[RASTER-41]]):

```fuga clean value=2x1[0.0;0.75] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      f (fn [k] (if (< 0.5 (texel a k)) (texel a k) 0.0))]
  (generate (rel 1.0) (fn [p] (f p.px))))
```

```fuga finding=E-LIFT-01@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      f (fn [k] (if (< 0.5 (texel a k)) 1.0 0.0))]
  (f (ivec2 0 0)))
```

Ein Operator, den nichts ruft, läuft an keiner Stelle; ob er auf oberster Ebene passt, sagt erst ein Aufruf ([[GPU-72]]):

```fuga clean value=1 size=2x1
(defop hell [(b (Texture Float))] -> Float (mean b :else 0.0))
1
```
