---
type: rule
id: IFACE-06
title: "Die Schreibweise von Interface, Instanz und derive"
status: decided
decisions:
  - "[[ADR-0063]]"
  - "[[ADR-0080]]"
implementation: "`interface_parts`, `instance_parts`, `derive_parts` und `where_fault` in [[59-interfaces]]; den Befund gibt [[FORM-01]]"
---
# IFACE-06 Die Schreibweise von Interface, Instanz und derive

> Interface, Instanz und `derive` schreiben sich wie `(definterface Lerp [t] (lerp [(a t) (b t) (w Float)] -> t))`, `(instance Lerp Float (lerp [a b w] …))` und `(derive Lerp Look)`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`(definterface Lerp [t] (lerp [(a t) (b t) (w Float)] -> t))`, `(instance Lerp Float (lerp [a b w] …))`, `(derive Lerp Look)` (W10).“, mit der Quelle kern 2 Nr. 6. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Z1.6 ([[ADR-0063]]), wie Z11 von [[ADR-0036]] es ankündigt. Ein Interface mit einer Methode, eine Instanz für `Float` und ein Aufruf; der Wert ist 1.5:

```fuga clean value=1.5
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(mischen 1.0 2.0)
```

Die Parameter einer Methode im Interface haben jeder einen Typ, wie die eines `defop`; ohne ihn ist das Interface anders geschrieben, als der Satz es zeigt (`E-FORM-03`, [[FORM-01]]):

```fuga finding=E-FORM-03@1
(definterface Mischen [t] (mischen [a b] -> t))
```

Ebenso ohne den Vektor um den Typparameter, eine Instanz, deren Methode kein Aufruf ist, und ein `derive` mit einem Typ zu wenig:

```fuga finding=E-FORM-03@1
(definterface Mischen t (mischen [(a t) (b t)] -> t))
```

```fuga finding=E-FORM-03@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float mischen)
```

```fuga finding=E-FORM-03@2
(defrecord Dot (id Int))
(derive Eq)
```

Eine Instanz ohne Namen des Interface und eine Methode im Interface ohne Pfeil sind ebenso anders geschrieben:

```fuga finding=E-FORM-03@1
(instance (Mischen) Float (mischen [a b] a))
```

```fuga finding=E-FORM-03@1
(definterface Mischen [t] (mischen [(a t) (b t)] t))
```

`:where` an einem `defop` trägt einen Vektor aus `(Interface t)` (kern 2 Nr. 2); ein anderer Wert ist anders geschrieben:

```fuga finding=E-FORM-03@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(defop mitte [(x t) (y t)] -> t :where (Mischen t) (mischen x y))
```

```fuga finding=E-FORM-03@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(defop mitte [(x t) (y t)] -> t :where [(Mischen Float)] (mischen x y))
```

Ebenso, wo statt des Namens des Interface etwas anderes steht:

```fuga finding=E-FORM-03@1
(defop f [(x t)] -> t :where [(1 t)] x)
```
