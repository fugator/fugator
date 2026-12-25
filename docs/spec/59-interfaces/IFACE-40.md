---
type: rule
id: IFACE-40
title: "Eine Instanz für einen Typ, den es nicht gibt"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`says_all` in [[59-interfaces]]"
---
# IFACE-40 Eine Instanz für einen Typ, den es nicht gibt

> Nennt eine Instanz einen Typ, den es nicht gibt, ist das ihr einziger Fehler am Typ; eine zweite mit einem anderen solchen Namen ist kein `E-TYP-14`.

Satz K17 ([[ADR-0150]]), zu Issue #456 (Punkt 14). `q` und `r` sind zwei Namen; dass es zwei Instanzen für denselben Typ sind ([[IFACE-05]]), sagt nichts:

```fuga finding=E-TYP-03@2,E-TYP-03@3
(definterface Z [t] (z [(x t)] -> Int))
(instance Z q (z [x] 1))
(instance Z r (z [x] 1))
```

Ebenso, wo nur ein Teil des Typs unbekannt ist:

```fuga finding=E-TYP-03@2,E-TYP-03@3
(definterface Z [t] (z [(x t)] -> Int))
(instance Z (List q) (z [x] 1))
(instance Z (List r) (z [x] 1))
```

```fuga finding=E-TYP-03@2,E-TYP-03@3
(defrecord P (a Float))
(instance Lerp q (lerp [a b t] a))
(derive Lerp r)
```

Zwei für einen bekannten Typ bleiben es:

```fuga finding=E-TYP-14@3
(definterface Z [t] (z [(x t)] -> Int))
(instance Z (List Int) (z [x] 1))
(instance Z (List Int) (z [x] 2))
```
