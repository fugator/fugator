---
type: rule
id: DEFOP-26
title: "Fest oder beliebig viele"
status: decided
source: "K1 Regel 3"
decisions:
  - "[[ADR-0063]]"
implementation: "`call_parts` in [[64-collections]]: An einer Operation mit beliebig vielen Argumenten ist jedes Keyword ein Wert"
---
# DEFOP-26 Fest oder beliebig viele

> Ein Operator hat entweder eine feste Zahl positioneller Parameter oder am Ende beliebig viele (`+`, `and`, `list`, `format`, `vec3`); dann hat er keine benannten.

Z1.18 ([[ADR-0063]]). `list` nimmt beliebig viele Argumente und hat keine benannten Parameter; `:k` ist hier also ein Wert ([[DEFOP-25]]), und eine Liste aus `Int` hat kein Keyword, `E-TYP-09` ([[TYPE-04]]):

```fuga finding=E-TYP-09@1
(count (list 1 :k 2))
```

Eine Liste aus Keywords ist gültig; der Wert ist 2:

```fuga clean value=2
(count (list :a :b))
```

`+` mit mehr als zwei Argumenten gehört der Bibliothek; daran hält das Modell an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(+ 1 2 3 4)
```

Dass ein `defop` eine feste Zahl hat, sagt [[DEFOP-35]].
