---
type: rule
id: IFACE-25
title: "Was `Hash` von selbst hat"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "der Eintrag für `Hash` in [[RAND-05]] mit `hashed`; `variable_has` und `derived_has` in [[59-interfaces]]"
---
# IFACE-25 Was `Hash` von selbst hat

> `Hash` haben von selbst die Typen, die [[RAND-05]] als Argumente von `hash` nennt.

Satz N55 zu W3 ([[ADR-0112]]).

```fuga finding=E-TYP-14@2
(defenum M (R) (W))
(derive Hash M)
```

Ein `Id` gehört nicht dazu, denn mit ihm gibt es „nichts zu rechnen“ ([[ID-01]]), und eine Liste auch nicht:

```fuga finding=E-TYP-12@2
(defrecord B (i Id))
(derive Hash B)
```

```fuga finding=E-TYP-12@2
(defrecord B (xs (List Int)))
(derive Hash B)
```

Ein Typparameter mit `(Hash t)` nimmt jeden davon; ohne ihn ist es der Fehler aus [[IFACE-03]]:

```fuga clean value=true
(defop salz [(x t)] -> Int :where [(Hash t)] (hash x))
(= (salz "a") (hash "a"))
```

```fuga finding=E-TYP-13@1
(defop salz [(x t)] -> Int (hash x))
(salz "a")
```
