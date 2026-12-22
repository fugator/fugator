---
type: rule
id: TIME-16
title: "Eine ShowTime von einer Duration abziehen"
status: decided
decisions:
  - "[[ADR-0099]]"
diagnostic: E-TYP-09
implementation: "`time_pair` in [[TIME-05]] gibt `-` mit einer `Duration` vorn und einer `ShowTime` hinten keinen Typ, und der Prüfer meldet `E-TYP-09` wie an jedem Paar, das [[TIME-05]] nicht nennt"
---
# TIME-16 Eine `ShowTime` von einer `Duration` abziehen

> `(- d t)` mit einer `Duration` `d` und einer `ShowTime` `t` ist `E-TYP-09`.

Aus F1, Teil 1, Antwort (a) ([[ADR-0099]], ohne Karte): `(- d t)` hat keinen Sinn; [[TIME-05]] liest der Satz für `-` mit der `ShowTime` vorn, enger, als er wörtlich dasteht („eine `ShowTime` und eine `Duration` mit `+` oder `-` eine `ShowTime`“).

```fuga finding=E-TYP-09@1
(- tick-dt now)
```

Mit der `ShowTime` vorn ist es eine `ShowTime` ([[TIME-05]]):

```fuga clean value=true,true
(< (- now tick-dt) now)
```
