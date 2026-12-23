---
type: rule
id: COLL-71
title: "sum und mean nehmen Vektoren und Farben"
status: proposed
decisions:
  - "[[ADR-0136]]"
implementation: "`ADDED` in [[54-types]] und [[73-library]], `added` in [[COLL-52]], `eval_mean` in [[COLL-53]]"
---
# COLL-71 `sum` und `mean` nehmen Vektoren und Farben

> `sum` und `mean` nehmen auch Vektoren und Farben und rechnen mit ihnen wie `+` und `/`.

Satz 1 von [[ADR-0136]]. Das Beispiel von Johannes' Karte; die Mitte liegt zwischen den beiden Punkten:

```fuga clean value=[1.0|2.0]
(let [m (mean [(vec2 0 0) (vec2 2 4)] :else (vec2 9 9))]
  [m.x m.y])
```

```fuga clean value=[4.5|6.5]
(let [s (sum [(vec2 1 2) (vec2 3 4) (vec2 0.5 0.5)])]
  [s.x s.y])
```

```fuga clean value=[4.0|6.0|8.0]
(let [s (sum [(vec3 1 2 3) (vec3 3 4 5)])]
  [s.x s.y s.z])
```

Bei einer Farbe rechnet auch der Kanal `a` mit, wie bei `+` ([[LIB-43]]). Die Mitte zwischen einem deckenden Rot und nichts ist ein halb durchsichtiges Rot:

```fuga clean value=[0.5|0.0|0.0|0.5]
(let [c (mean [(rgb 1 0 0) (rgba 0 0 0 0)] :else (rgb 0 0 0))]
  [c.r c.g c.b c.a])
```

Über `IVec2` und `IVec3` rundet `mean` jede Komponente zur Null hin, wie jede Division zweier `Int` ([[NUM-13]]):

```fuga clean value=[-1|2]
(let [m (mean [(ivec2 0 0) (ivec2 -3 5)] :else (ivec2 9 9))]
  [m.x m.y])
```

So rechnet 26-schwarm die Mitte der Nachbarn ([[COLL-09]]):

```fuga clean value=[1.0|2.0]
(defrecord Boid (pos Vec2) (vel Vec2))
(let [nb    [(Boid :pos (vec2 0 0) :vel (vec2 1 0)) (Boid :pos (vec2 2 4) :vel (vec2 0 1))]
      mitte (mean (for-each [o nb] o.pos) :else (vec2 0 0))]
  [mitte.x mitte.y])
```

Welche Elemente es sind, darf auch erst der Aufruf zeigen, wie bei `+` ([[LIB-34]]):

```fuga clean value=[1.0|2.0]
(let [f (fn [xs] (sum xs))
      s (f [(vec2 1 2)])]
  [s.x s.y])
```

Passt sie nicht, ist das Argument falsch ([[TYPE-32]]):

```fuga finding=E-TYP-09@2
(let [f (fn [xs] (sum xs))]
  (f [true]))
```

Eine Zahl, ein Vektor oder eine Farbe kommt immer heraus. Als Bedingung ist die Summe darum falsch, was auch in der Liste steht, und der richtige Aufruf in Zeile 2 bekommt keinen zweiten Befund:

```fuga finding=E-TYP-09@1
(let [f (fn [x] (if (sum [x]) 1 2))]
  (f 1))
```

```fuga finding=E-TYP-09@1
(let [f (fn [x] (mean [x] :else true))]
  (f 1))
```

Ebenso als Dauer, auch in einem `fn`, den niemand aufruft ([[FN-09]]):

```fuga finding=E-TYP-09@1
(let [f (fn [xs] (if true (seconds 1) (sum xs)))]
  1)
```

Legt nichts sonst fest, was die Sammlung trägt, tut es die Stelle, an der die Summe steht:

```fuga clean value=1
(let [f (fn [xs] (if (< (sum xs) 3) 1 2))]
  (f []))
```

```fuga clean value=[0.0|0.0]
(let [xs []
      s  (if true (sum xs) (vec2 9 9))]
  [s.x s.y])
```

```fuga finding=E-TYP-01@1
(let [xs []]
  (sum xs))
```

Neben `+` und überall sonst, wo auch ein Vektor stehen kann, legt die Stelle es nicht fest. `(+ 1 (sum []))` ergab bisher 1, weil `sum` nur Zahlen nahm, und ist jetzt `E-TYP-01` ([[TYPE-13]]). Wer den Typ hinschreibt, bekommt die 1 weiter:

```fuga finding=E-TYP-01@1
(+ 1 (sum []))
```

```fuga clean value=1
(+ 1 (sum (list Int)))
```

Den Typ von `p` kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]); gerechnet wird auch mit seinen Vektoren:

```fuga clean value=2x1[0.25;0.75] size=2x1
(generate (rel 1.0)
          (fn [p] (let [m (mean (for-each [i (range 2)] p.uv) :else p.uv)] m.x)))
```

Eine Liste trägt nur einen Typ ([[COLL-05]]). Anders als bei `+` steht in ihr darum keine Zahl neben einem Vektor:

```fuga finding=E-TYP-09@1
(sum [(vec2 1 2) 1])
```

Das gilt auch, wenn die Zahl von einem Port kommt, dessen Typ der Prüfer kennt ([[PORT-17]]):

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(n Float :init 0.5)] (send 2.0 -> n))
(let [s (sum [(vec2 1 2) (port a n)])]
  s.x)
```

Wo der Prüfer den Typ eines Elements nicht sieht, wie bei `p`, vergleicht das Modell beim Rechnen, und es hält an, statt Verschiedenes zu addieren:

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0)
          (fn [p] (let [s (sum (for-each [i (range 2)] (if (< i 1) p.uv (vec3 1 1 1))))] s.x)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0)
          (fn [p] (let [m (mean (for-each [i (range 2)] (if (< i 1) p.uv (ivec2 1 1))) :else p.uv)] m.x)))
```

Eine Zahl ist keine Sammlung, und daneben fehlt nicht auch noch der Typ ihrer Elemente:

```fuga finding=E-TYP-07@1
(+ 1 (sum 1))
```

`:else` hat den Typ der Elemente; eine Zahl steht dort nicht für einen Vektor:

```fuga finding=E-TYP-09@1
(mean [(vec2 0 0)] :else 0)
```

```fuga finding=E-TYP-09@1
(let [f (fn [xs] (mean xs :else (vec2 9 9)))]
  (f [1.5]))
```

`min-of` und `max-of` vergleichen, und Vektoren haben kein `<`. Eine Dauer nehmen `sum` und `mean` nicht, obwohl `+` es tut ([[TIME-05]]); danach hat die Karte nicht gefragt:

```fuga finding=E-TYP-09@1
(min-of [(vec2 1 2)] :else (vec2 0 0))
```

```fuga finding=E-TYP-09@1
(sum [(seconds 1.0) (seconds 2.0)])
```
