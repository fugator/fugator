---
type: rule
id: IFACE-36
title: "Eine Methode über Raster"
status: decided
decisions:
  - "[[ADR-0111]]"
implementation: "`call_method` und `Method.at` in [[59-interfaces]]."
---
# IFACE-36 Eine Methode über Raster

> Gibt es für ein Raster keine Instanz, wird die Methode über das Raster geliftet, wenn sie mit dessen Texel-Typ ein Texel-Operator ist.

Satz N6 zu Karte K3 und Punkt W3 ([[ADR-0111]]). [[IFACE-11]] gilt dann an jedem Texel, wie [[RASTER-30]] die Rechnung beschreibt; eine Instanz für das Raster selbst geht vor ([[RASTER-32]]).

```fuga clean value=2x1[0.5;1.5] size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] (* x 2.0)))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (hell a))
```

```fuga clean value=2.0 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] (* x 2.0)))
(instance Hell (Texture Float) (hell [x] 2.0))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (hell a))
```

So mischen `lerp` und mit ihm `mix` ([[LIB-29]]) Bilder, auch mit einem Bild als Gewicht:

```fuga clean value=2x1[0.625;0.875] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (mix a 1.0 0.5))
```

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      bild (mix (rgb 0 0 0) (rgb 1 1 1) a)]
  bild.g)
```

Hat auch der Texel-Typ keine Instanz, ist es `E-TYP-12`:

```fuga finding=E-TYP-12@4 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] (* x 2.0)))
(let [a (generate (rel 1.0) (fn [p] 1))]
  (hell a))
```

```fuga finding=E-TYP-12@1 size=2x1
(lerp (generate (rel 1.0) (fn [p] 1)) (generate (rel 1.0) (fn [p] 2)) 0.5)
```

Eine Methode, die etwas anderes nimmt oder gibt als Texel-Typen, ist kein Texel-Operator und wird nicht geliftet ([[RASTER-31]]):

```fuga finding=E-TYP-12@4 size=2x1
(definterface Name [t] (name [(x t)] -> String))
(instance Name Float (name [x] "Zahl"))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (name a))
```

Eine Instanz für das Raster selbst geht vor; ohne sie rechnet die Methode je Texel, auch wo ein anderes Interface eine für das Raster hat:

```fuga clean value=2x1[0.5;1.5] size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(definterface Dunkel [t] (dunkel [(x t)] -> Float))
(instance Hell Float (hell [x] (* x 2.0)))
(instance Dunkel (Texture Float) (dunkel [x] 1.0))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (hell a))
```

Steht neben dem Raster ein Wert, der kein Texel ist, wird nicht geliftet; der Befund steht am Raster:

```fuga finding=E-TYP-09@6 size=2x1
(definterface Misch [t] (misch [(x t) (y Float)] -> Float))
(instance Misch String (misch [x y] y))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (misch
    "x"
    a))
```

Im GPU-Körper hat ein Wert auf der GPU denselben Typ wie sein Texel ([[GPU-79]]); so genügt dessen Instanz dort auch einem `:where`. Auf oberster Ebene sind es zwei Typen, und ein `:where` verlangt die Instanz für den, der da steht ([[IFACE-03]]):

```fuga clean value=2x1[0.5;1.5] size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (* x 2.0)))
(defop heller [(x t)] -> t :where [(Hell t)] (hell x))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (heller (texel a p.px)))))
```

```fuga finding=E-TYP-12@5 size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (* x 2.0)))
(defop heller [(x t)] -> t :where [(Hell t)] (hell x))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (heller (texel a (ivec2 0 0))))
```

```fuga finding=E-TYP-12@5 size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (* x 2.0)))
(defop heller [(x t)] -> t :where [(Hell t)] (hell x))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      f (fn [k] (let [r (heller (texel a k))] r))]
  [(f (ivec2 0 0)) (mean (generate (rel 1.0) (fn [p] (f p.px))) :else 0.0)])
```

Der Körper der Methode rechnet je Texel mit dessen Wert, auch in einem `if`:

```fuga clean value=2x1[1.0;2.0] size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] (if (< x 0.5) 1.0 2.0)))
(hell (generate (rel 1.0) (fn [p] p.uv.x)))
```
