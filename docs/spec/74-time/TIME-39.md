---
type: rule
id: TIME-39
title: "days-between"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-39 days-between

> `(days-between a b)` ist die Zahl der Tage vom `Date` `a` bis zum `Date` `b`, negativ, wenn `b` davor liegt.

Satz N111 zu P3 ([[ADR-0133]]).

```fuga clean value=2
(days-between 2026-12-22 2026-12-24)
```

```fuga clean value=-365
(days-between 2027-12-24 2026-12-24)
```

```fuga finding=E-TYP-09@1
(days-between 18:00 2026-12-24)
```

## Modell

```python
list_signature('days-between', [DATE, DATE], INT)


@form('days-between')
def eval_days_between(node, env, run):
    a, b = library_values('days-between', node, env, run)
    return b.days - a.days
```
