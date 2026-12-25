---
type: rule
id: FAIL-28
title: "`Result` mit der falschen Zahl von Typen"
status: decided
diagnostic: E-TYP-03
decisions:
  - "[[ADR-0125]]"
implementation: "`type_from` in [[54-types]] nimmt `Result` mit einem oder zwei Typen (`LEFT_OUT`)"
---
# FAIL-28 `Result` mit der falschen Zahl von Typen

> `Result` mit keinem oder mit mehr als zwei Typen ist `E-TYP-03`.

Satz S1b, Johannes' Antwort auf Karte 1 ([[ADR-0125]]):

```fuga finding=E-TYP-03@1
(defop f [(r (Result))] -> Int 1)
1
```

```fuga finding=E-TYP-03@1
(defop f [(r (Result Int Int Int))] -> Int 1)
1
```

```fuga clean value=1
(defop f [(r (Result Int))] -> Int 1)
(defop g [(r (Result Int String))] -> Int 1)
1
```
