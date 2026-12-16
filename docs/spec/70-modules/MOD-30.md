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

Auch in einem Programm aus einem Modul: Das eigene `Eq` verdeckt das der Bibliothek, also schreibt `derive` eine Instanz des eigenen, und was das gibt, weiß nur die Bibliothek ([[IFACE-07]]):

```fuga clean open=library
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
