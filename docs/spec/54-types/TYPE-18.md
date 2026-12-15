---
type: rule
id: TYPE-18
title: "Jeder Aufruf legt die Typvariablen für sich fest"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`instantiate` in [[54-types]], wie [[TYPE-16]]"
---
# TYPE-18 Jeder Aufruf legt die Typvariablen für sich fest

> Jeder Aufruf eines generischen `defop` legt dessen Typvariablen für sich fest.

Z4 ([[ADR-0063]]). Der Satz folgt aus [[TYPE-01]] („in den Argumenten eines Aufrufs, auch eines generischen“) und aus F1 B von [[ADR-0036]] („Generisch ist nur `defop`“). Hier legt der erste Aufruf `t` auf `Bool` fest, der zweite auf `Int`; der Wert ist 1:

```fuga clean value=1
(defop gleich [(x t)] -> t x)
(if (gleich true) (gleich 1) 2)
```

Ein `fn`, an den ein `let` bindet, ist nicht generisch; mit zwei Typen gebraucht ist er `E-TYP-10` ([[FN-10]]):

```fuga finding=E-TYP-10@2
(let [g (fn [x] x)]
  (if (g true) (g 1) 2))
```
