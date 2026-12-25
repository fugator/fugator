---
type: rule
id: GPU-80
title: "Ein Körper hat die Typen seiner Aufrufe"
status: decided
decisions:
  - "[[ADR-0111]]"
implementation: "`sides` in [[54-types]] hält fest, wo ein `(GpuValue T)` auf ein `T` traf; `two_types` in [[GPU-79]] und `calls_on_top` in [[GPU-81]] fragen für jede solche Stelle, wo sie läuft."
---
# GPU-80 Ein Körper hat die Typen seiner Aufrufe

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

Ein zweiter Name für den Operator, den `fn` oder die Methode ist dasselbe wie der erste ([[FN-05]]):

```fuga clean value=2x1x1[0;0]
(defop zeichne [(g (Fn [Bool] Int))] -> (Volume Int)
  (generate (vox 2 1 1) (fn [p] (g true))))
(let [ps (pool Int :capacity 2)
      y  (let [] zeichne)
      z  y]
  (z (fn [x] (if x (count ps) 0))))
```

```fuga finding=E-TYP-09@4
(defop nimm [(g (Fn [Bool] Int))] -> Int (g true))
(let [ps (pool Int :capacity 2)
      z  nimm]
  (z (fn [x] (if x (count ps) 0))))
```

```fuga clean value=2x1x1[0;0]
(let [ps (pool Int :capacity 2)
      f  (let [] (fn [g] (generate (vox 2 1 1) (fn [p] (g true)))))
      z  f]
  (z (fn [x] (if x (count ps) 0))))
```

```fuga clean value=2x1x1[0;0]
(definterface Malt [t]
  (mal [(x t) (g (Fn [Bool] Int))] -> (Volume Int)))
(instance Malt Int
  (mal [x g] (generate (vox 2 1 1) (fn [p] (g true)))))
(let [ps (pool Int :capacity 2)
      z  mal]
  (z 1 (fn [x] (if x (count ps) 0))))
```

```fuga clean value=2x1x1[0;0]
(definterface Ruft [t] (ruft [(x t) (g (Fn [] Int))] -> Int))
(instance Ruft Int (ruft [x g] (g)))
(let [ps (pool Int :capacity 2)
      z  ruft]
  (generate (vox 2 1 1) (fn [p] (z 1 (fn [] (count ps))))))
```

```fuga finding=E-TYP-09@5
(definterface Ruft [t] (ruft [(x t) (g (Fn [] Int))] -> Int))
(instance Ruft Int (ruft [x g] (g)))
(let [ps (pool Int :capacity 2)
      z  ruft]
  (z 1 (fn [] (count ps))))
```

Ebenso, wenn der Operator oder die Methode eine Funktion zurückgibt; sie läuft, wo das Ergebnis gerufen wird:

```fuga clean value=2x1x1[0;0]
(defop reicht [(g (Fn [Bool] Int))] -> (Fn [Bool] Int) g)
(let [ps (pool Int :capacity 2)
      z  reicht
      h  (z (fn [x] (if x (count ps) 0)))]
  (generate (vox 2 1 1) (fn [p] (h true))))
```

```fuga clean value=2x1x1[0;0]
(definterface Reicht [t]
  (reicht [(x t) (g (Fn [Bool] Int))] -> (Fn [Bool] Int)))
(instance Reicht Int (reicht [x g] g))
(let [ps (pool Int :capacity 2)
      h  (reicht 1 (fn [x] (if x (count ps) 0)))]
  (generate (vox 2 1 1) (fn [p] (h true))))
```

```fuga finding=E-LIFT-01@2 size=2x1
(defop heller [(a (Texture Float))] -> (Fn [IVec2] Float)
  (fn [k] (if (< 0.5 (texel a k)) 1.0 0.0)))
(let [z heller
      h (z (generate (rel 1.0) (fn [p] p.uv.x)))]
  (h (ivec2 0 0)))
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

Ein Operator, den nichts ruft, läuft an keiner Stelle; ob er auf oberster Ebene passt, sagt erst ein Aufruf ([[GPU-81]]):

```fuga clean value=1 size=2x1
(defop hell [(b (Texture Float))] -> Float (mean b :else 0.0))
1
```

Ein `fn` darin, den niemand benutzt, lässt seinen Typ offen ([[TYPE-13]]), auch wo der Operator im GPU-Körper läuft:

```fuga clean value=2x1[0.5;0.5] size=2x1
(defop hell [(a t)] -> Float
  (let [f (fn [x] x)] 0.5))
(generate (rel 1.0) (fn [p] (hell p.uv.x)))
```

So ruft derselbe `fn` auch oben mit einem Wert auf der GPU und im Körper mit einer Zahl aus `p`, in welcher Reihenfolge sie auch stehen; oder er liest ein Raster an beiden Stellen:

```fuga clean value=2x1[0.5;1.5] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      f (fn [x] (* x 2.0))
      m (f (mean a :else 0.0))]
  (generate (rel 1.0) (fn [p] (f p.uv.x))))
```

```fuga clean value=[gpu[1.0]|gpu[1.0]] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      f (fn [x] x)
      b (generate (rel 1.0) (fn [p] (f (* 2.0 p.uv.x))))
      m (f (mean b :else 0.0))]
  [m (mean b :else 0.0)])
```

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [f (fn [t k] (texel t k))
      g (fn [b] (let [m (f b (ivec2 0 0))] (generate (rel 1.0) (fn [p] (f b p.px)))))]
  (g (generate (rel 1.0) (fn [p] p.uv.x))))
```

Ein Parameter, der erst an seinem Aufruf ein Raster ist, passt nicht zu einem `fn`, der oben eine Zahl nimmt:

```fuga finding=E-TYP-09@3 size=2x1
(let [f (fn [x] (* x 2.0))
      m (f 1.0)
      g (fn [b] (generate (rel 1.0) (fn [p] (f b))))]
  (g (fill (rel 1.0) 0.5)))
```
