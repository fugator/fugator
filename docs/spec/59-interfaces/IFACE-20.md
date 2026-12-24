---
type: rule
id: IFACE-20
title: "Mehrere Interfaces in einem `derive`"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`derive_parts` und `declare_derives` in [[59-interfaces]]"
---
# IFACE-20 Mehrere Interfaces in einem `derive`

> `(derive A B … T)` steht für `(derive A T)`, `(derive B T)` und so fort.

Satz N50 zu P12 ([[ADR-0112]]), wie in `31-daten` Zeile 40.

```fuga clean value=true
(defrecord Besuch (name String) (dauer Float))
(derive Eq Hash Besuch)
(let [b (Besuch :name "Anna" :dauer 1.5)] (= b b))
```

Zweimal dasselbe ist die zweite Instanz ([[IFACE-05]]):

```fuga finding=E-TYP-14@2
(defrecord L (x Float))
(derive Eq Eq L)
```
