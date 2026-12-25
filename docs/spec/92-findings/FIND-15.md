---
type: rule
id: FIND-15
title: "Eine Instanz, die falsch geschrieben ist"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`not_given` und `may_give` in [[59-interfaces]]"
---
# FIND-15 Eine Instanz, die falsch geschrieben ist

> Ob ein Typ eine Instanz hat, die eine falsch geschriebene `instance` oder ein falsch geschriebenes `derive` nennt, prüft der Prüfer nicht.

Satz S5h aus dem Nachtrag des Pakets ([[ADR-0109]]). Ohne ihn bekäme jeder Aufruf von `xwert` mit einem `Float` dazu ein `E-TYP-12` ([[IFACE-04]]), und alle verschwänden mit der Reparatur einer Zeile:

```fuga finding=E-FORM-03@2
(definterface Achse [t] (xwert [(a t)] -> t))
(instance Achse Float (xwert a))
(xwert 2.5)
```

Fehlt dem `derive` ein Name, zählt der, der dasteht. Hier könnte `Dot` gemeint sein:

```fuga finding=E-FORM-03@2
(defrecord Dot (id Int))
(derive Eq)
(= (Dot :id 1) (Dot :id 1))
```

Für einen anderen Typ und für ein anderes Interface sagt die falsche Form nichts, und die fehlende Instanz bleibt ein Fehler:

```fuga finding=E-FORM-03@2,E-TYP-12@3
(definterface Achse [t] (xwert [(a t)] -> t))
(instance Achse Float (xwert a))
(xwert true)
```

```fuga finding=E-FORM-03@2,E-TYP-12@3
(defrecord Dot (id Int))
(derive Lerp Dot 1)
(= (Dot :id 1) (Dot :id 1))
```

Ein `derive` in einer anderen Form steht am falschen Ort ([[REC-12]]); auch das ist falsch geschrieben ([[FIND-09]]):

```fuga finding=E-FORM-04@2
(defrecord Dot (id Int))
(let [a (derive Eq Dot)]
  (= (Dot :id 1) (Dot :id 1)))
```

Dass ein Vergleich die Werte vergleicht, bleibt dabei wahr, und ein `Id` darin ist im GPU-Körper ein Fehler ([[ID-08]]), auch wo ein `:where` nach `Eq` fragt:

```fuga finding=E-FORM-03@2,E-GPU-17@4 size=2x1
(defenum P (A Id) (B))
(derive P)
(defop f [(x t)] -> Bool :where [(Eq t)] (= x x))
(let [q (A (id-of 1))] (generate (rel 1.0) (fn [p] (if (f q) 1.0 0.0))))
```

Ein Wort zu viel macht aus dem `derive` keines für einen anderen Typ:

```fuga finding=E-FORM-03@2
(defrecord Dot (id Int))
(derive Eq Dot 1)
(= (Dot :id 1) (Dot :id 1))
```

Dieselbe Instanz, aber der Aufruf braucht ein anderes Interface:

```fuga finding=E-FORM-03@3,E-TYP-12@4
(definterface Achse [t] (xwert [(a t)] -> t))
(definterface Weg [t] (weg [(a t)] -> t))
(instance Achse Float (xwert a))
(weg 2.5)
```

Fehlt einer `instance` der Typ, steht an seiner Stelle eine Methode; so schreibt sich keine Instanz ([[IFACE-06]]), und gemeint sein könnte jeder Typ:

```fuga finding=E-FORM-03@2
(definterface Achse [t] (xWert [(a t)] -> t))
(instance Achse
  (xWert [a] a))
(xWert 2.5)
```

Was in einer Instanz am falschen Ort steht, prüft der Prüfer nicht, und es kann den Typ eines Namens festlegen ([[FIND-14]]):

```fuga finding=E-FORM-04@2
(let [xs (list)]
  (instance Achse Float (xwert [a] (append xs [a]))))
```
