---
type: rule
id: MOD-30
title: "Ein Typ verdeckt einen Namen der Bibliothek"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`meaning` in [[70-modules]] fragt nach den eigenen Namen und denen, die `use` bringt, bevor es nach `given` fragt"
---
# MOD-30 Ein Typ verdeckt einen Namen der Bibliothek

> Ein Record, ein Enum, ein Fall oder ein Interface, das wie ein Name der Bibliothek heißt, verdeckt diesen in seinem Modul und dort, wohin `use` es bringt.

N35 zu F11, Karte 11 ([[ADR-0073]]).

`Eq` gibt K5 der Bibliothek ([[IFACE-07]]); das eigene verdeckt es:

```fuga clean value=1
(definterface Eq [t] (gleich [(a t) (b t)] -> Bool))
1
```

Ebenso ein Record, der wie ein Typ der Bibliothek heißt, hier wie der eines Paars ([[DATA-01]]); was `pair` gibt, bleibt das Paar der Bibliothek:

```fuga clean value=true
(defrecord Pair (links Int) (rechts Int))
(let [p (Pair :links 2 :rechts 3)]
  (= (pair p.links p.rechts) (pair 2 3)))
```

Auch am ersten Platz einer Liste, wo sonst ein Typ stehen kann ([[COLL-05]]):

```fuga clean value=1
(defrecord Curve (a Int))
(count (list (Curve :a 1)))
```

Die eigene `Camera` ist keine Kamera der Bibliothek ([[CAM-03]]), und die eigene `Texture` kein Raster ([[RASTER-01]]):

```fuga finding=E-TYP-09@3 size=2x2
(defrecord Camera (hoehe Float))
(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)])
  :camera (Camera :hoehe 2.0)
  :fragment (fn [f i] (rgb 1.0 0.0 0.0)))
```

```fuga clean value=1
(defrecord Texture (breite Int))
(let [t (Texture :breite 1)] t.breite)
```

Ebenso ein eigenes `Mesh` und eine eigene `Curve`; was `mesh` und `curve` geben, hat deren Felder nicht:

```fuga finding=E-TYP-11@3,E-TYP-11@4 size=2x2
(defrecord Mesh (zahl Int))
(defrecord Curve (zahl Int))
[(let [m (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)])] m.zahl)
 (let [c (curve (list Vec2))] c.zahl)]
```

Auch in einem Programm aus einem Modul: Das eigene `Eq` verdeckt das der Bibliothek, und für ein Interface des Programms schreibt `derive` keine Instanz ([[IFACE-32]]):

```fuga finding=E-TYP-16@3
(definterface Eq [t] (gleich [(a t) (b t)] -> Bool))
(defrecord P (x Int))
(derive Eq P)
1
```

Ohne das eigene `Eq` schreibt `derive` die Instanz von `Eq` der Bibliothek ([[IFACE-01]]):

```fuga clean value=true
(defrecord P (x Int))
(derive Eq P)
(= (P :x 1) (P :x 1))
```

Auch wo der eigene Name selbst falsch ist ([[REC-13]]): `sin` meint in Zeile 2 das Enum und nicht mehr die Funktion, also sagt der Prüfer nichts über deren Argument:

```fuga finding=E-NAME-04@1 open=library
(defenum sin (A))
(sin "x")
```

Heißt daneben ein Operator so, gilt dasselbe, gleich welche Definition oben steht. Die Nachrichten von `sens` sind die der Bibliothek ([[DEVICE-02]]):

```fuga finding=E-NAME-04@3
(OscIn sens :port 9000 :out [(m (Events OscMessage))])
(defrecord OscMessage (x Int))
(defop OscMessage [] -> Int 1)
(count (port sens m))
```

```fuga finding=E-NAME-04@2
(OscIn sens :port 9000 :out [(m (Events OscMessage))])
(defop OscMessage [] -> Int 1)
(defrecord OscMessage (x Int))
(count (port sens m))
```

Auch für ein Interface: `misch` ist das des eigenen `Lerp`, und dieses hat keine Instanz für `Float` ([[IFACE-11]]):

```fuga finding=E-NAME-04@2,E-TYP-12@3
(definterface Lerp [t] (misch [(a t) (b t) (w Float)] -> t))
(defop Lerp [(k Int)] -> Int k)
(misch 1.0 2.0 0.5)
```

```fuga finding=E-NAME-04@1,E-TYP-12@3
(defop Lerp [(k Int)] -> Int k)
(definterface Lerp [t] (misch [(a t) (b t) (w Float)] -> t))
(misch 1.0 2.0 0.5)
```

Mit Vorsatz meint `TouchPoint` den Record der Bibliothek ([[MOD-21]]), auch neben zwei eigenen Definitionen:

```fuga finding=E-NAME-04@3
(use input :as in)
(defrecord TouchPoint (n Int))
(defop TouchPoint [] -> Int 1)
(let [f (in/TouchPoint :id 1 :pos (vec2 0.5 0.5))]
  f.id)
```
