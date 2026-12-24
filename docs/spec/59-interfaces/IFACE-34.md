---
type: rule
id: IFACE-34
title: "Genau ein Typparameter"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0130]]"
implementation: "`one_parameter` in [[59-interfaces]]"
---
# IFACE-34 Genau ein Typparameter

> Ein eigenes Interface hat genau einen Typparameter; jede andere Zahl ist `E-FORM-03` an der Definition.

Satz N10 zu P11 ([[ADR-0130]]), an der Stelle von [[IFACE-04]]; er beantwortet [[NR-41]]. Gültig; ein Interface allein ist eine Definition, und `main` ist leer ([[TICK-04]]):

```fuga clean
(definterface Mischen [t]
  (mischen [(a t) (b t) (w Float)] -> t))
```

Zwei Typparameter und keiner:

```fuga finding=E-FORM-03@1
(definterface Trifft [a b]
  (trifft [(x a) (y b)] -> Bool))
```

```fuga finding=E-FORM-03@1
(definterface Leer []
  (leer [(x Int)] -> Bool))
```

Ein großgeschriebener Name ist ein Typ und kein Typparameter ([[TYPE-08]]):

```fuga finding=E-FORM-03@1
(definterface Viel [Int]
  (viel [(x Int)] -> Int))
```

So auch `22-pga` in Zeile 18, mit einem Pfeil in der Klammer. Was es damit will, die Produkte zweier Typen, schreibt ein eigenes Rechenzeichen ([[SIGN-01]]):

```fuga finding=E-FORM-03@1
(definterface Mul [a b -> c]
  (mul [(x a) (y b)] -> c))
```

Der Befund steht am `definterface`, auch wo die Klammer in der nächsten Zeile steht:

```fuga finding=E-FORM-03@1
(definterface Trifft
  [a b]
  (trifft [(x a) (y b)] -> Bool))
```

Die eingebauten Rechnungen mit Vektoren, etwa `(* v 2.0)` ([[LIB-33]]), betrifft das nicht; sie gehören zur Bibliothek.
