---
type: rule
id: IFACE-27
title: "Wie `id-of` einen Wert mit `Hash` nimmt"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`part_of` und `id_part` in [[ID-04]]"
---
# IFACE-27 Wie `id-of` einen Wert mit `Hash` nimmt

> Nach `(derive Hash T)` nehmen `id-of` und `new-id` einen Wert von `T` als einen Wert dieses Typs, verschieden von jedem Wert eines anderen Typs.

Satz N57 zu W3 ([[ADR-0112]]): Gleich heißt „vom selben Typ“ ([[ID-04]]), und schon heute gibt `(id-of (vec2 1.0 2.0))` ein anderes `Id` als `(id-of 1.0 2.0)`.

```fuga clean value=false
(defrecord B (n Int))
(derive Hash B)
(= (id-of (B :n 1)) (id-of 1))
```

```fuga clean value=true
(defrecord B (n Int))
(derive Hash B)
(= (id-of (B :n 1)) (id-of (B :n 1)))
```

```fuga clean value=false
(defrecord B (n Int))
(defrecord C (n Int))
(derive Hash B)
(derive Hash C)
(= (id-of (B :n 1)) (id-of (C :n 1)))
```

```fuga clean value=false
(defenum F (A) (B (n Int)))
(derive Hash F)
(= (id-of (B 7)) (id-of 1 7))
```

Auch zwei Paare verschiedenen Typs sind verschieden ([[DATA-07]]):

```fuga clean value=false
(= (id-of (pair 1 "a")) (id-of (pair 1.0 "a")))
```

Ohne `derive` ist es `E-TYP-09`, wie an `hash`:

```fuga finding=E-TYP-09@2
(defrecord B (n Int))
(let [i (id-of (B :n 1))] 1)
```

```fuga finding=E-TYP-09@2
(defrecord B (n Int))
(let [i (new-id (B :n 1))] 1)
```
