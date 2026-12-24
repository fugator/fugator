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
