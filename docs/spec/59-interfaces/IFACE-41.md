---
type: rule
id: IFACE-41
title: "Auch eine Instanz mit Fehler wird geprüft"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`define_instances` in [[59-interfaces]]"
---
# IFACE-41 Auch eine Instanz mit Fehler wird geprüft

> Die Methoden einer Instanz, die nicht passt oder die es schon gibt, prüft der Prüfer wie die jeder anderen; ein Parameter, von dem das Interface nichts sagt, gilt dabei wie ein Loch.

Satz K18 ([[ADR-0150]]), zu Issue #456 (Punkt 16). `y` ist ein Parameter zu viel ([[IFACE-09]]), und `(+ y true)` ist daneben falsch, was immer `y` wäre:

```fuga finding=E-TYP-16@3,E-TYP-09@4
(definterface Z [t] (z [(x t)] -> Int))
(instance Z Int
  (z [x y]
    (+ y true)))
```

```fuga finding=E-TYP-16@2
(definterface Z [t] (z [(x t)] -> Int))
(instance Z Int (z [x y] (+ x y)))
```

Ein Typ an einem Parameter ist auch einer zu viel; im Körper gilt der, den das Interface nennt, und was kein Name ist, bindet nichts:

```fuga finding=E-TYP-16@2,E-TYP-09@2
(definterface Z [t] (z [(x t)] -> Int))
(instance Z Int (z [(x Float)] (+ x true)))
```

```fuga finding=E-TYP-16@2,E-TYP-09@2
(definterface Z [t] (z [(x t)] -> Bool))
(instance Z Int (z [(x (List Int))] (not x)))
```

```fuga finding=E-TYP-16@2,E-TYP-09@2
(definterface Z [t] (z [(x t)] -> Int))
(instance Z Int (z [3] (+ 1 true)))
```

```fuga finding=E-TYP-16@2,E-TYP-09@2
(definterface Z [t] (z [(x t)] -> Int))
(instance Z Int (z [((a) 3)] (+ 1 true)))
```

Eine zweite Instanz für denselben Typ ist `E-TYP-14` ([[IFACE-05]]), und was in ihr falsch ist, steht daneben:

```fuga finding=E-TYP-14@3,E-TYP-09@5
(definterface Z [t] (z [(x t)] -> Int))
(instance Z Int (z [x] 1))
(instance Z Int
  (z [x]
    (+ x true)))
```

```fuga finding=E-TYP-14@3,E-TYP-16@3
(definterface Z [t] (z [(x t)] -> Int))
(instance Z Int (z [x] 1))
(instance Z Int)
```

Eine Methode, die das Interface nicht kennt, und eine mit zu wenigen Parametern:

```fuga finding=E-TYP-16@2,E-TYP-16@4,E-TYP-07@5
(definterface Z [t] (z [(x t)] -> Int))
(instance Z Int
  (z [x] 1)
  (y [x]
    (count 5)))
```

```fuga finding=E-TYP-16@3,E-TYP-09@4
(definterface Z [t] (z [(x t) (y t)] -> Int))
(instance Z Int
  (z [x]
    true))
```
