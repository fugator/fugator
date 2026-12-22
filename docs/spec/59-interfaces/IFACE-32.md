---
type: rule
id: IFACE-32
title: "Wer welche Instanz schreibt"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-TYP-16
implementation: "`declare_instances` und `declare_derives` in [[59-interfaces]]"
---
# IFACE-32 Wer welche Instanz schreibt

> Eine `instance` von `Eq`, `Ord` oder `Hash` und ein `derive` mit einem Interface des Programms sind `E-TYP-16`.

Satz N63 zu W6 ([[ADR-0112]]): Die Bibliothek verlässt sich beim Gruppieren und Sortieren darauf, dass aus a = b auch b = a folgt und dass `<` nicht im Kreis geht; an einer Instanz von Hand sieht das kein Prüfer.

```fuga finding=E-TYP-16@2
(defrecord L (x Float))
(instance Eq L (= [a b] true))
```

```fuga finding=E-TYP-16@2
(defrecord L (x Float))
(instance Ord L (< [a b] true))
```

```fuga finding=E-TYP-16@2
(defrecord L (x Float))
(instance Hash L (hash [a] 1))
```

Was `derive` für ein Interface des Programms schreiben soll, sagt nichts:

```fuga finding=E-TYP-16@3
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(defrecord L (x Float))
(derive Mischen L)
```

Das gilt auch, wenn das Interface des Programms heißt wie eines der Bibliothek und es verdeckt ([[MOD-30]]), wie `Lerp` in `08-smooth` (Z7):

```fuga finding=E-TYP-16@3
(definterface Lerp [t] (lerpen [(a t) (b t) (w Float)] -> t))
(defrecord L (x Float))
(derive Lerp L)
```

Ein Operator, der dann das Interface der Bibliothek braucht, kann es nicht nennen; die Meldung sagt es ([[IFACE-03]]):

```pycon
>>> facts = gather(read('(definterface Ord [t] (vor [(a t) (b t)] -> Bool))\n(defop ordne [(xs (List t))] -> (List t) :where [(Ord t)] (sort xs))\n1'))
>>> [(f.code, f.line, f.text) for f in typing(facts).found.values()]
[('E-TYP-13', 2, 'ordne braucht (Ord t); Ord ist hier das der Bibliothek, das Interface des Programms verdeckt seinen Namen')]
```

Eine Instanz eines eigenen Interfaces und eine von `Lerp` schreibt das Programm:

```fuga clean value=1.0
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] a))
(mischen 1.0 2.0)
```

```fuga clean value=1.0
(defrecord L (x Float))
(instance Lerp L (lerp [a b w] a))
(let [m (lerp (L :x 1.0) (L :x 2.0) 0.5)] m.x)
```

Von `Lerp` hat ein Typ höchstens eine ([[IFACE-05]]):

```fuga finding=E-TYP-14@3
(defrecord L (x Float))
(instance Lerp L (lerp [a b w] a))
(derive Lerp L)
```

```fuga finding=E-TYP-14@1
(instance Lerp Float (lerp [a b w] a))
1
```
