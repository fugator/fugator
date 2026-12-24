---
type: rule
id: TIME-38
title: "time-between? mit zwei gleichen Uhrzeiten"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`eval_time_between` in [[TIME-36]]"
---
# TIME-38 time-between? mit zwei gleichen Uhrzeiten

> Sind `a` und `b` gleich, ist es falsch.

Satz N110 zu P3 ([[ADR-0133]]).

```fuga clean value=false
(time-between? 10:00 10:00 10:00)
```

```fuga clean value=false
(time-between? 12:00 10:00 10:00)
```
