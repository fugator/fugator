---
type: rule
id: TYPE-07
title: "Was vom Loch abhängt"
status: dropped
decisions:
  - "[[ADR-0036]]"
implementation: "`typed` im Prüfer der Typen ([[54-types]]): Was an einem Loch hängt, bekommt keinen Typ, der einen Befund gäbe"
---
# TYPE-07 Was vom Loch abhängt

> Wo kein Typ erwartet wird, prüft das Modell nicht weiter, was vom Loch abhängt.

Die Regel ist mit [[ADR-0150]] (Karte 2) weggefallen: Was neben einem Loch ein Befund ist, sagt jetzt [[TYPE-35]]. Ihre Beispiele stehen dort und in [[REC-04]] weiter; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Bestätigt als Z9 ([[ADR-0036]]), nach `ne-abschluss.md` 6.1a F3: "wo keiner erwartet wird, ist der Typ unbekannt, und was davon abhängt, wird nicht weiter geprüft und meldet keine Folgefehler". "Das Modell" meint in diesem Satz den Prüfer, also was Fugator beim Übersetzen prüft, wie F3 es sagt; das ausführbare Modell sagt, was dabei herauskommen muss. Hier erwartet nichts einen Typ für `p`. Ob `p` ein Feld `farbe` hat, wird deshalb nicht geprüft, und das Programm ist gültig, ohne Wert:

```fuga clean value=_ unfinished=1
(let [p _]
  p.farbe)
```

Ist `p` ein `Int`, hat es kein Feld `farbe`, und das ist ein Fehler ([[REC-04]]):

```fuga finding=E-TYP-11@2
(let [p 1]
  p.farbe)
```

Ebenso ein Aggregat über einem Loch und was seinen Wert liest:

```fuga clean value=[] unfinished=1
(let [m (mean _ :else 0.0)]
  (for-each [x (list Float)] (= m x)))
```

```fuga clean value=false unfinished=1
(let [ps _]
  (changed? (readback (count ps) 0)))
```

Eine Zahl ist es auf der CPU wie auf der GPU, und kein Text passt dazu:

```fuga finding=E-TYP-09@2 unfinished=1
(let [ps _]
  (+ "a" (count ps)))
```

Ein Loch am Kopf eines Aufrufs sagt nichts über die Argumente. `p` ist die 1 und bekommt von ihm keinen anderen Typ:

```fuga finding=E-TYP-11@2 unfinished=1
(let [p 1 f _]
  [(f p) p.x])
```

```fuga finding=E-FORM-04@1,E-TYP-11@2
(let [p 1 z (defop g [(x Float)] -> Float x)]
  (+ p.x (g p)))
```

Lässt ein Loch offen, welchen Typ die Texel haben, kann eine Instanz für das Raster selbst die richtige sein. Sie mischt nicht Texel für Texel ([[FADE-18]], [[RASTER-32]]), und zwei Größen sind dann kein Fehler:

```fuga clean value=1 size=2x1 unfinished=3,3
(instance Lerp (Texture Int) (lerp [a b w] a))
(defenum S (L) (R))
(let [q (xfade (L) ((L) (fill (rel 1.0) _)) ((R) (fill (rel 0.5) _)))] 1)
```

```fuga clean value=1 size=2x1 unfinished=3,3
(definterface H [t] (g [(a t) (b t)] -> t))
(instance H (Texture Int) (g [a b] a))
(let [q (g (fill (rel 1.0) _) (fill (rel 0.5) _))] 1)
```

Ohne eine solche Instanz mischt `xfade` sie Texel für Texel:

```fuga finding=E-GROESSE-01@2 size=2x1 unfinished=2,2
(defenum S (L) (R))
(let [q (xfade (L) ((L) (fill (rel 1.0) _)) ((R) (fill (rel 0.5) _)))] 1)
```

Über einem Loch sagt auch ein `for-each` nicht, ob es eine Liste oder Events gibt. Es passt an beide Stellen:

```fuga clean value=1 unfinished=1
(defop f [(es (Events Int))] -> (Events Int) (for-each [e _] (+ e 1)))
1
```

```fuga clean value=1 unfinished=1
(defop f [(xs (List Int))] -> (List Int) (for-each [x _] (+ x 1)))
1
```

Ist der Körper eines `for-each` ein Loch, kann es auch eine Wirkung werden, und das `for-each` ist dann `Unit` ([[EFFECT-05]]). Vor dem letzten Ausdruck eines Körpers ist es deshalb kein Fehler:

```fuga clean value=[1|2] unfinished=1
(let [xs [1 2]] (for-each [x xs] _) xs)
```

Steht im Körper kein Loch, wird aus ihm keine Wirkung mehr, auch wenn der Prüfer seinen Typ nicht kennt:

```fuga finding=E-PORT-03@1,E-TYP-08@1
(let [xs [1 2]] (for-each [x xs] (control c)) xs)
```

Der Prüfer sieht einen Operator auch dort, wo ein `fn` ihn nur mit einem Loch ruft; der andere Aufruf bringt eine Textur:

```fuga clean value=_ size=3x1 unfinished=2
(let [f (fn [t k] (texel t k))
      g (fn [b] (let [m (f b (ivec2 0 0))] (generate (rel 1.0) (fn [p] (f _ p.px)))))]
  (g (generate (rel 1.0) (fn [p] p.uv.x))))
```
