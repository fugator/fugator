---
type: rule
id: DEFOP-40
title: "Ein Name, eine Signatur, außer an Rechenzeichen"
status: decided
decisions:
  - "[[ADR-0130]]"
implementation: "kein eigener Code: die Befunde in [[DEFOP-11]] und [[IFACE-11]]; die Rechenzeichen in [[SIGN-01]] und [[SIGN-05]]"
---
# DEFOP-40 Ein Name, eine Signatur, außer an Rechenzeichen

> Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces und über die Rechenzeichen `+`, `-`, `*` und `/`.

Satz N2 zu W1 ([[ADR-0130]]), an der Stelle von [[DEFOP-28]]. Zwei `defop` desselben Namens sind `E-NAME-02` ([[DEFOP-11]]), auch mit anderen Typen:

```fuga finding=E-NAME-02@2
(defop f [(x Float)] -> Float x)
(defop f [(x Int)] -> Int x)
(f 1)
```

Über ein Interface nimmt jeder Aufruf die Instanz für seinen Typ ([[IFACE-11]]); der Wert ist 3.0:

```fuga clean value=3.0
(definterface Groesse [t] (groesse [(x t)] -> Float))
(instance Groesse Float (groesse [x] x))
(instance Groesse Int (groesse [x] 1.0))
(+ (groesse 2.0) (groesse 3))
```

`count` geht über eine Liste und über einen Pool, nach der Ausnahme aus P11 von [[ADR-0052]] ([[COLL-01]]); das ergibt 2 und 1, zusammen 3:

```fuga clean value=3
(+ (count (list 1 2)) (count (append (pool Int :capacity 2 :domain :cpu) [1])))
```

Auch mit eigenen Typen gilt das für jeden Namen außer den vier Rechenzeichen:

```fuga finding=E-NAME-02@4
(defrecord Meter (wert Float))
(defrecord Bruch (z Int) (n Int))
(defop plus [(a Meter) (b Meter)] -> Meter a)
(defop plus [(a Bruch) (b Bruch)] -> Bruch a)
```

`+` darf es für beide geben ([[SIGN-01]]); 1.5 Meter und 5/6 sind die zwei Summen:

```fuga clean value=1.5
(defrecord Meter (wert Float))
(defrecord Bruch (z Int) (n Int))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop + [(a Bruch) (b Bruch)] -> Bruch
  (Bruch :z (+ (* a.z b.n) (* b.z a.n)) :n (* a.n b.n)))
(let [m (+ (Meter :wert 1.0) (Meter :wert 0.5))]
  m.wert)
```

```fuga clean value=56
(defrecord Meter (wert Float))
(defrecord Bruch (z Int) (n Int))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop + [(a Bruch) (b Bruch)] -> Bruch
  (Bruch :z (+ (* a.z b.n) (* b.z a.n)) :n (* a.n b.n)))
(let [b (+ (Bruch :z 1 :n 2) (Bruch :z 1 :n 3))]
  (+ (* 10 b.z) b.n))
```
