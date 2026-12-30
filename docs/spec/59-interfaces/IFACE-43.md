---
type: rule
id: IFACE-43
title: "Was eine Instanz für eine weitere Typvariable nicht brauchen darf"
status: decided
diagnostic: E-TYP-13
decisions:
  - "[[ADR-0183]]"
implementation: "`wants_where` in [[59-interfaces]]"
---
# IFACE-43 Was eine Instanz für eine weitere Typvariable nicht brauchen darf

> Braucht eine Instanz für eine weitere Typvariable ihrer Methode ein Interface, ist es `E-TYP-13` in der Zeile der Methode, mit dem Vorschlag, der Stelle im `definterface` einen festen Typ zu geben oder einen `defop` zu schreiben.

Antwort 1 auf [[NR-249]]. Eine weitere Typvariable ist ein kleingeschriebener Name in der Signatur einer Methode, der nicht der Typparameter des Interface ist ([[TYPE-08]]). Welchen Typ sie hat, weiß erst der Aufruf, und kein `:where` könnte sagen, was die Instanz für ihn braucht: Eine Instanz hat keines ([[IFACE-06]]). Der Fehler steht darum, wo er gemacht wird, wie bei einem `defop` ohne `:where` ([[IFACE-03]]). `zwei` hat neben `x` die Typvariable `y`, und die Instanz für `Bool` ruft für sie `hell` auf:

```fuga finding=E-TYP-13@4
(definterface Hell [x] (hell [(t x)] -> Float))
(definterface Zwei [x] (zwei [(t x) (u y)] -> Float))
(instance Hell Float (hell [x] 7.0))
(instance Zwei Bool (zwei [x y] (hell y)))
(zwei true 1.0)
```

Er steht auch da, wenn niemand sie aufruft, und in der Zeile der Methode:

```fuga finding=E-TYP-13@5
(definterface Hell [x] (hell [(t x)] -> Float))
(definterface Zwei [x] (zwei [(t x) (u y)] -> Float))
(instance Hell Float (hell [x] 7.0))
(instance Zwei Bool
  (zwei [x y]
    (+ 1.0
       (hell y))))
```

Mit dem festen Typ `Float` an der Stelle gilt es:

```fuga clean value=7.0
(definterface Hell [x] (hell [(t x)] -> Float))
(definterface Zwei [x] (zwei [(t x) (u Float)] -> Float))
(instance Hell Float (hell [x] 7.0))
(instance Zwei Bool (zwei [x y] (hell y)))
(zwei true 1.0)
```

Und als `defop`, der in seinem `:where` beide nennt:

```fuga clean value=8.0
(definterface Hell [x] (hell [(t x)] -> Float))
(instance Hell Float (hell [x] 7.0))
(instance Hell Bool (hell [x] (if x 1.0 0.0)))
(defop zwei [(t x) (u y)] -> Float :where [(Hell x) (Hell y)] (+ (hell t) (hell u)))
(zwei true 1.0)
```

Auch `=` und `<` brauchen ein Interface ([[IFACE-15]], [[IFACE-16]]), und ein `defop` mit `:where` verlangt es für sein Argument:

```fuga finding=E-TYP-13@2
(definterface Passt [x] (passt [(t x) (a y) (b y)] -> Bool))
(instance Passt Bool (passt [x a b] (= a b)))
(passt true 1 2)
```

```fuga finding=E-TYP-13@5
(definterface Hell [x] (hell [(t x)] -> Float))
(definterface Zwei [x] (zwei [(t x) (u y)] -> Float))
(instance Hell Float (hell [x] 7.0))
(defop doppelt [(x t)] -> Float :where [(Hell t)] (* 2.0 (hell x)))
(instance Zwei Bool (zwei [x y] (doppelt y)))
(zwei true 1.0)
```

Für den Typparameter selbst steht in der Instanz ihr Typ, und dessen Interface hat er oder nicht ([[IFACE-11]]); hier ruft die Instanz für `Bool` die für `Bool`:

```fuga clean value=2.0
(definterface Hell [x] (hell [(t x)] -> Float))
(definterface Zwei [x] (zwei [(t x) (u y)] -> Float))
(instance Hell Bool (hell [x] 2.0))
(instance Zwei Bool (zwei [x y] (hell x)))
(zwei true "a")
```

Ein Vorschlag genügt je Methode, und jede hat ihren:

```fuga finding=E-TYP-13@5,E-TYP-13@6
(definterface Hell [x] (hell [(t x)] -> Float))
(definterface Zwei [x] (zwei [(t x) (u y)] -> Float) (drei [(t x) (u y)] -> Float))
(instance Hell Float (hell [x] 7.0))
(instance Zwei Bool
  (zwei [x y] (+ (hell y) (hell y)))
  (drei [x y] (hell y)))
```

```pycon
>>> [f.text for f in typing(gather(read('(definterface Passt [x] (passt [(t x) (a y)] -> Bool))\n(instance Passt Bool (passt [x a] (= a a)))'))).found.values()]
['passt braucht (Eq y) für eine weitere Typvariable; gib der Stelle im definterface einen festen Typ, oder schreibe einen defop']
```
