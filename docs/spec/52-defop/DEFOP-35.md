---
type: rule
id: DEFOP-35
title: "Ein defop hat eine feste Zahl positioneller Parameter"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`param_parts` in [[52-defop]]: Ein Parameter ist `(p Typ)` oder `:p (p Typ …)`; der Befund in [[DEFOP-34]]"
---
# DEFOP-35 Ein defop hat eine feste Zahl positioneller Parameter

> Ein `defop` hat eine feste Zahl positioneller Parameter.

N11 zu P6 ([[ADR-0063]]). Ein Argument zu viel ist `E-AUFRUF-01` ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@2
(defop minus [(a Float) (b Float)] -> Float (- a b))
(minus 3.0 1.0 2.0)
```

Mit zweien ist der Wert 2.0:

```fuga clean value=2.0
(defop minus [(a Float) (b Float)] -> Float (- a b))
(minus 3.0 1.0)
```
