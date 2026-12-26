---
type: rule
id: LAYER-05
title: "Eine Methode baut keine Kurve über einer Typvariable"
status: proposed
diagnostic: E-ZEICHNEN-01
decisions:
  - "[[ADR-0150]]"
implementation: "`vertex_built` in [[DRAW-97]]"
---
# LAYER-05 Eine Methode baut keine Kurve über einer Typvariable

> Baut eine Methode in einer `instance` eine Kurve oder ein Mesh über einer Typvariable `v`, ist das `E-ZEICHNEN-01` in der Zeile des Aufrufs, der baut, außer die Methode hat im `definterface` einen Parameter `(Curve v)` oder `(Mesh v)`.

Satz K4 ([[ADR-0150]]), die Antwort auf [[NR-195]]. Es ist dieselbe Regel wie für einen `defop` ([[DRAW-97]]), denn der Körper einer Methode wird ebenso für jeden Typ geprüft. `w` steht hier für jeden Typ, auch für einen, der kein Eckpunkt ist:

```fuga finding=E-ZEICHNEN-01@3
(definterface Bau [t] (bau [(x t) (ys (List w))] -> Int))
(instance Bau Int (bau [x ys]
  (let [n (curve ys)] x)))
1
```

Bringt ein Parameter der Methode selbst eine Kurve oder ein Mesh über `w`, ist es ein Eckpunkt:

```fuga clean value=1
(definterface Bau [t] (bau [(x t) (k (Curve w)) (ys (List w))] -> Int))
(instance Bau Int (bau [x k ys]
  (let [n (curve ys)] x)))
(bau 1 (curve [(vec2 0.0 0.0)]) [(vec2 1.0 1.0)])
```

```fuga clean value=1
(definterface Bau [t] (bau [(x t) (m (Mesh w)) (ys (List w))] -> Int))
(instance Bau Int (bau [x m ys]
  (let [n (mesh ys)] x)))
(bau 1 (mesh [(vec2 0.0 0.0)]) [(vec2 1.0 1.0)])
```

Ein Parameter einer anderen Methode zählt nicht:

```fuga finding=E-ZEICHNEN-01@6
(definterface Bau [t]
  (leg [(x t) (k (Curve w))] -> Int)
  (bau [(x t) (ys (List w))] -> Int))
(instance Bau Int
  (leg [x k] x)
  (bau [x ys] (let [n (curve ys)] x)))
1
```

Für den Typparameter setzt die Instanz ihren Typ ein, und an ihm ist nichts offen ([[DRAW-07]]):

```fuga finding=E-ZEICHNEN-01@2
(definterface Bau [t] (bau [(x t)] -> Int))
(instance Bau Float (bau [x] (let [k (curve [x])] 1)))
(bau 1.0)
```
