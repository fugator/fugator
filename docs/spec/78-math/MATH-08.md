---
type: rule
id: MATH-08
title: "`tau`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-08 `tau`

> `tau` ist die `Float`, die 2π am nächsten liegt.

Satz N7 zu P2 ([[ADR-0107]]). Das Doppelte einer `Float` ist genau, also ist `tau` genau das Doppelte von `pi`, mit den Bits 0x40C90FDB.

```fuga clean value=6.2831854820251465
tau
```

```fuga clean value=true
(= tau (* 2.0 pi))
```

## Modell

```python
TAU = float_result(2 * math.pi, 'tau')
NAMES['tau'] = lambda node, run: TAU
GIVEN['tau'] = FLOAT
```
