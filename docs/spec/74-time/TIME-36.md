---
type: rule
id: TIME-36
title: "time-between? am selben Tag"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-36 time-between? am selben Tag

> Liegt `a` vor `b`, ist `(time-between? c a b)` wahr, wenn `c` nicht vor `a` und vor `b` liegt.

Satz N108 zu P3 ([[ADR-0133]]).

```fuga clean value=[true|false|false]
[(time-between? 10:00 10:00 18:00) (time-between? 18:00 10:00 18:00) (time-between? 09:59:59 10:00 18:00)]
```

```fuga finding=E-TYP-09@1
(time-between? wall-clock 10:00 18:00)
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

## Modell

```python
list_signature('time-between?', [TIME_OF_DAY] * 3, BOOL)


@form('time-between?')
def eval_time_between(node, env, run):
    c, a, b = library_values('time-between?', node, env, run)
    return a <= c < b if a < b else c >= a or c < b if b < a else False
```
