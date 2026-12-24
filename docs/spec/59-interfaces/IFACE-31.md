---
type: rule
id: IFACE-31
title: "`derive` für einen Typ der Bibliothek"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-TYP-12
implementation: "`declare_derives` in [[59-interfaces]]"
---
# IFACE-31 `derive` für einen Typ der Bibliothek

> Ein `derive` für einen Typ, den das Programm nicht definiert und der das Interface nicht hat, ist `E-TYP-12`.

Satz N62 zu P6 ([[ADR-0112]]).

```fuga finding=E-TYP-12@1
(derive Eq Unit)
```

```fuga finding=E-TYP-12@1
(derive Lerp Int)
```

```fuga finding=E-TYP-12@1
(derive Ord Bool)
```

Hat der Typ das Interface schon, ist es eine zweite Instanz ([[IFACE-05]]):

```fuga finding=E-TYP-14@1
(derive Lerp Float)
```

```fuga finding=E-TYP-14@1
(derive Ord String)
```

```fuga finding=E-TYP-14@1
(derive Hash Vec2)
```

```fuga finding=E-TYP-14@1
(derive Lerp Vec2)
```

```fuga clean value=1
(defrecord L (x Float))
(derive Lerp L)
1
```
