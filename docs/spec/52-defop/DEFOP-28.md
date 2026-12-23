---
type: rule
id: DEFOP-28
title: "Ein Name, eine Signatur"
status: dropped
source: "K1 Regel 4, Satz 2"
decisions:
  - "[[ADR-0063]]"
implementation: "kein eigener Code: die Befunde in [[DEFOP-11]] und [[IFACE-11]]"
---
# DEFOP-28 Ein Name, eine Signatur

> Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.

Die Regel ist mit [[ADR-0130]] weggefallen: Eigene Typen dürfen `+`, `-`, `*` und `/` selbst festlegen, und den Satz mit dieser Ausnahme sagt [[DEFOP-40]]. Ihre Beispiele stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Z1.20 ([[ADR-0063]]). Zwei `defop` desselben Namens sind `E-NAME-02` ([[DEFOP-11]]), auch mit anderen Typen:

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
