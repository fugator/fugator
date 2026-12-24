---
type: rule
id: IFACE-22
title: "`<` an einem Typ ohne `Ord`"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-TYP-12
implementation: "`ordering` in [[54-types]] fragt `has` in [[59-interfaces]]"
---
# IFACE-22 `<` an einem Typ ohne `Ord`

> `<` an Werten eines Typs ohne `Ord`, der weder ein Vektor noch `Color` noch `Id` ist, ist `E-TYP-12`.

Satz N59 zu P11 ([[ADR-0112]]), wie `=` an einem Typ ohne `Eq` ([[IFACE-01]]).

```fuga finding=E-TYP-12@2
(defrecord V (a Int))
(< (V :a 1) (V :a 2))
```

```fuga finding=E-TYP-12@1
(< true false)
```

```fuga finding=E-TYP-12@1
(min true false)
```

```fuga finding=E-TYP-12@1
(< (Some 1) (Some 2))
```

```fuga finding=E-TYP-12@1
(< [1 2] [1 3])
```

An Vektoren, an `Color` und an `Id` bleibt es `E-TYP-09` ([[LIB-33]], [[ID-01]]):

```fuga finding=E-TYP-09@1
(< (vec2 1.0 2.0) (vec2 1.0 2.0))
```

```fuga finding=E-TYP-09@1
(< (id-of 1) (id-of 2))
```

```fuga clean value=true
(defrecord V (a Int))
(derive Ord V)
(< (V :a 1) (V :a 2))
```
