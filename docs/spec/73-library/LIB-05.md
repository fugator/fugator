---
type: rule
id: LIB-05
title: "`and`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-05 `and`

> `(and a b)` ist wahr, wenn `a` und `b` wahr sind, und sonst falsch.

Satz N5 zu W3 ([[ADR-0088]]). Wie bei jedem Operator rechnet `and` jedes Argument (kern 1.1); seine Argumente sind `Bool`.

```fuga clean value=false
(and true false true)
```

```fuga clean value=true
(and true true)
```

```fuga finding=E-TYP-09@1
(and true 1)
```

`and` gibt einen `Bool`:

```fuga finding=E-TYP-09@1
(+ 1 (and true true))
```

## Modell

```python
LOGIC['and'] = lambda a, b: a and b
```
