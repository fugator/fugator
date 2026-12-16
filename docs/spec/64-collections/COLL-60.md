---
type: rule
id: COLL-60
title: "Die leere Liste aus einem Typ"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`written_as_type` in [[64-collections]]"
---
# COLL-60 Die leere Liste aus einem Typ

> `(list T)` mit einem Typ `T` ist die leere Liste aus `T`, für jeden Typ.

N20 zu P14 ([[ADR-0063]]). Auch eine Liste ist ein Typ; die leere Liste aus Listen hat kein Element, und der Wert ist 0:

```fuga clean value=0
(count (list (List Int)))
```

Ebenso aus `Float`:

```fuga clean value=0
(count (list Float))
```

Ein leerer Startwert braucht seinen Typ so ([[PREV-08]]).
