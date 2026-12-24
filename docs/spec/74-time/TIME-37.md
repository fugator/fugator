---
type: rule
id: TIME-37
title: "time-between? über Mitternacht"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`eval_time_between` in [[TIME-36]]"
---
# TIME-37 time-between? über Mitternacht

> Liegt `b` vor `a`, ist es wahr, wenn `c` nicht vor `a` oder vor `b` liegt.

Satz N109 zu P3 ([[ADR-0133]]). Das Licht von halb sieben bis eins (F3):

```fuga clean value=[true|true|false|false]
[(time-between? 00:30 18:30 01:00) (time-between? 18:30 18:30 01:00) (time-between? 01:00 18:30 01:00) (time-between? 18:29:59 18:30 01:00)]
```
