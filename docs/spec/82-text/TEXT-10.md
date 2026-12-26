---
type: rule
id: TEXT-10
title: "Wie eine `Float` geschrieben wird"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-10 Wie eine `Float` geschrieben wird

> Der Text einer `Float` steht ohne Exponent, bis zum Punkt mit Nullen aufgefüllt und mit mindestens einer Ziffer vor und nach dem Punkt.

Satz N14 zu P4 ([[ADR-0112]]).

```fuga clean value="12.0"
(str 12.0)
```

```fuga clean value="0.00001"
(str 0.00001)
```

```fuga clean value="10000000000.0"
(str (* 100000.0 100000.0))
```

```fuga clean value="-0.0"
(str -0.0)
```

```fuga clean value="-2.5"
(str -2.5)
```

## Modell

```python
def text_of_float(x):
    if not math.isfinite(x):
        return show_value(x)                             # TEXT-11
    d, p = shortest(abs(x)) if x else (0, 0)
    digits_of = str(d) + '0' * p if p > 0 else str(d).rjust(1 - p, '0')
    whole, fraction = (digits_of, '0') if p >= 0 else (digits_of[:p], digits_of[p:])
    return ('-' if str(x).startswith('-') else '') + whole + '.' + fraction
```
