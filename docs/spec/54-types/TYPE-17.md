---
type: rule
id: TYPE-17
title: "Kein Feldpfad auf eine Typvariable"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`fields_of` in [[54-types]]: Eine Typvariable hat kein Feld; der Befund in [[REC-04]]"
---
# TYPE-17 Kein Feldpfad auf eine Typvariable

> Ein Feldpfad auf einen Wert, dessen Typ eine Typvariable ist, ist `E-TYP-11`.

Z3 ([[ADR-0063]]). Der Satz folgt aus kern 3 Nr. 5: Die Typvariable steht für jeden Typ, auch für einen ohne das Feld, und der Körper eines generischen `defop` wird für jeden Typ geprüft, nicht je Aufruf, so wie [[IFACE-03]] `:where` an der Definition verlangt. Der Fehler steht in der Zeile des Feldpfads, auch ohne Aufruf:

```fuga finding=E-TYP-11@1
(defop lage [(x t)] -> Float x.pos)
```

Auch ein Aufruf mit einem Record, der das Feld hat, ändert daran nichts:

```fuga finding=E-TYP-11@1
(defop lage [(x t)] -> Float x.pos)
(defrecord P (pos Float))
(lage (P :pos 1.0))
```

Mit dem Record als Typ des Parameters ist der Feldpfad gültig; der Wert ist 0.5:

```fuga clean value=0.5
(defrecord Dot (id Int) (pos Float))
(defop lage [(x Dot)] -> Float x.pos)
(let [d (Dot :id 1 :pos 0.5)] (lage d))
```
