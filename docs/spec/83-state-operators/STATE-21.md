---
type: rule
id: STATE-21
title: "Der Typ von `time-true`"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "die Signatur in [[STATE-20]]"
---
# STATE-21 Der Typ von `time-true`

> `(time-true c)` ist eine `Duration`.

Satz N21, die Antwort A auf Karte 3 ([[ADR-0113]]), wie `tick-dt` ([[TIME-04]]). Man vergleicht sie mit einer Dauer oder macht mit `seconds` eine Zahl daraus.

```fuga clean value=false,false,false,true
(< (seconds 0.04) (time-true true))
```

```fuga finding=E-TYP-09@1
(< 10.0 (time-true true))
```

```fuga finding=E-TYP-09@1
(* 0.05 (sqrt (time-true true)))
```
