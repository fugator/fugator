---
type: rule
id: LIB-06
title: "`or`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-06 `or`

> `(or a b)` ist wahr, wenn `a` oder `b` wahr ist, und sonst falsch.

Satz N6 zu W3 ([[ADR-0088]]).

```fuga clean value=true
(or false false true)
```

```fuga clean value=false
(or false false)
```

## Modell

```python
LOGIC['or'] = lambda a, b: a or b
```
