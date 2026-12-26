---
type: rule
id: IFACE-24
title: "Enums ordnen"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# IFACE-24 Enums ordnen

> `(derive Ord E)` ordnet zwei Werte eines Enums nach der Folge ihrer Fälle in `defenum` und bei gleichem Fall nach dem Payload wie die Felder eines Records.

Satz N54 zu P11 ([[ADR-0112]]).

```fuga clean value=true
(defenum G (Klein) (Gross))
(derive Ord G)
(< (Klein) (Gross))
```

```fuga clean value=false
(defenum G (Klein) (Gross))
(derive Ord G)
(< (Gross) (Klein))
```

Erst der Fall, dann der Payload:

```fuga clean value=true
(defenum F (Zahl Int Int) (Leer))
(derive Ord F)
(and (< (Zahl 9 9) (Leer)) (< (Zahl 1 2) (Zahl 1 3)))
```

```fuga clean value=false
(defenum F (Zahl Int Int) (Leer))
(derive Ord F)
(< (Zahl 2 0) (Zahl 1 9))
```

Von selbst hat ein Enum kein `Ord`:

```fuga finding=E-TYP-12@2
(defenum G (Klein) (Gross))
(< (Klein) (Gross))
```

## Modell

```python
def payload_in_order(a, b):
    if isinstance(a, Case) and isinstance(b, Case) and a.name in NUMBERS and b.name in NUMBERS:
        return (a.payload, b.payload) if a.name == b.name else ([NUMBERS[a.name]], [NUMBERS[b.name]])
    return None


IN_THEIR_ORDER.append(payload_in_order)
```
