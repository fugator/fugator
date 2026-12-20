---
type: rule
id: LIB-07
title: "`-` mit einem Argument oder mehr"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-07 `-` mit einem Argument oder mehr

> `-` nimmt ein Argument oder mehr.

Satz N7, die Antwort A auf Karte 5 ([[ADR-0088]]).

```fuga clean value=-5
(- 5)
```

```fuga clean value=7
(- 10 1 2)
```

```fuga finding=E-AUFRUF-01@1
(-)
```

## Modell

```python
MANY['-'] = (1, None)
```
