---
type: rule
id: LIB-23
title: "`fract`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-23 `fract`

> `(fract x)` ist `x` minus die größte ganze Zahl nicht über `x`, gerechnet wie `-` mit zwei `Float` ([[NUM-11]]).

Satz N23 zu Karte 2 ([[ADR-0088]]).

```fuga clean value=0.75
(fract -1.25)
```

```fuga clean value=0.5
(fract 3.5)
```

## Modell

```python
SCALAR['fract'] = lambda x: float_result(x - SCALAR['floor'](x), f'fract mit {x}')
```
