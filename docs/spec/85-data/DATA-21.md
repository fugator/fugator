---
type: rule
id: DATA-21
title: "Ein Schlüssel ohne Ordnung"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-TYP-12
implementation: "`where_holds` in [[59-interfaces]], das die Signatur in [[DATA-20]] fragt"
---
# DATA-21 Ein Schlüssel ohne Ordnung

> Hat der Typ von `(f x)` kein `Ord`, ist `sort-by` `E-TYP-12`.

Satz N39 zu P10 ([[ADR-0112]]). Er gilt auch für einen `Vec2`, an dem `<` selbst `E-TYP-09` ist ([[IFACE-22]]).

```fuga finding=E-TYP-12@1
(count (sort-by [(vec2 1.0 0.0)] (fn [v] v)))
```

```fuga finding=E-TYP-12@1
(count (sort-by [true false] (fn [b] b)))
```

```fuga clean value=1
(count (sort-by [(vec2 1.0 0.0)] (fn [v] v.x)))
```

Steht der Schlüssel für einen Typ, den erst der Aufruf festlegt, sagt `:where` am `defop`, dass er `Ord` braucht ([[IFACE-16]]):

```fuga finding=E-TYP-13@1
(defop geordnet [(xs (List t))] -> (List t) (sort-by xs (fn [x] x)))
(count (geordnet [2 1]))
```

```fuga clean value=[1|2]
(defop geordnet [(xs (List t))] -> (List t) :where [(Ord t)] (sort-by xs (fn [x] x)))
(geordnet [2 1])
```
