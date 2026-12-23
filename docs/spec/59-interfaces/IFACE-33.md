---
type: rule
id: IFACE-33
title: "Eine Methode heißt nicht wie ein Rechenzeichen"
status: decided
diagnostic: E-NAME-04
decisions:
  - "[[ADR-0130]]"
implementation: "`method_name` in [[IFACE-10]]: Ein Rechenzeichen beginnt nicht mit einem Kleinbuchstaben"
---
# IFACE-33 Eine Methode heißt nicht wie ein Rechenzeichen

> Eine Methode eines eigenen Interfaces heißt nicht `+`, `-`, `*` oder `/`; sonst meldet der Prüfer `E-NAME-04`.

Satz N9 zu W3 ([[ADR-0130]]). Nach [[IFACE-10]] gilt für den Namen einer Methode, was für den eines `defop` gilt; dass ein `defop` wie ein Rechenzeichen heißen darf ([[SIGN-01]]), gilt für sie nicht. Sonst gäbe es zwei Wege zu demselben Zeichen.

```fuga finding=E-NAME-04@3
(defrecord Motor (s Float))
(definterface Move [t]
  (* [(m Motor) (x t)] -> t))
```

```fuga finding=E-NAME-04@2,E-NAME-04@3,E-NAME-04@4,E-NAME-04@5
(definterface Rechnen [t]
  (+ [(a t) (b t)] -> t)
  (- [(a t)] -> t)
  (* [(a t) (b t)] -> t)
  (/ [(a t) (b t)] -> t))
```

Unter einem Wort geht es, auch mit einem festen Typ daneben; der Wert ist 6.0:

```fuga clean value=6.0
(defrecord Motor (s Float))
(definterface Move [t]
  (bewege [(m Motor) (x t)] -> t))
(instance Move Float
  (bewege [m x] (* m.s x)))
(bewege (Motor :s 2.0) 3.0)
```
