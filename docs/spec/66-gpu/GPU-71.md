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

Ein `fn`, den ein Operator als Parameter bekommt, läuft, wo der Operator ihn ruft, und einer, den ein `let` weiterreicht, wo der letzte Name steht:

```fuga clean value=2x1x1[0;0]
(defop zeichne [(g (Fn [Bool] Int))] -> (Volume Int)
  (generate (vox 2 1 1) (fn [p] (g true))))
(let [ps (pool Int :capacity 2)]
  (zeichne (fn [x] (if x (count ps) 0))))
```

```fuga finding=E-TYP-09@3
(defop nimm [(g (Fn [Bool] Int))] -> Int (g true))
(let [ps (pool Int :capacity 2)]
  (nimm (fn [x] (if x (count ps) 0))))
```

```fuga clean value=2x1x1[0;0]
(let [ps (pool Int :capacity 2)
      f  (let [] (fn [x] (if x (count ps) 0)))
      g  f]
  (generate (vox 2 1 1) (fn [p] (g true))))
```

```fuga finding=E-TYP-09@2
(let [ps (pool Int :capacity 2)
      f  (fn [x] (if x (count ps) 0))
      r  (generate (vox 2 1 1) (fn [p] (f true)))]
  (f true))
```

Ein Delegate läuft, wo sein Operator steht:

```fuga finding=E-TYP-09@2
(let [ps (pool Int :capacity 2)]
  (iterate 0 2 (fn [acc i] (if false acc (count ps)))))
```

```fuga clean value=2x1x1[0;0]
(let [ps (pool Int :capacity 2)]
  (generate (vox 2 1 1) (fn [p] (iterate 0 2 (fn [acc i] (if false acc (count ps)))))))
```

Ein Operator, den nichts ruft, läuft an keiner Stelle; ob er auf oberster Ebene passt, sagt erst ein Aufruf ([[GPU-72]]):

```fuga clean value=1 size=2x1
(defop hell [(b (Texture Float))] -> Float (mean b :else 0.0))
1
```
