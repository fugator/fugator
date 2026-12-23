---
type: rule
id: TEXT-17
title: "Wie gerundet wird"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-17 Wie gerundet wird

> Gerundet wird dort der genaue Wert der `Float` zur nächsten Zahl mit so vielen Stellen und bei Gleichstand zu der mit gerader letzter Ziffer.

Satz N77 zu P18 ([[ADR-0112]]), wie `round` ([[LIB-22]]). 0.125 und 2.5 stehen genau in der Mitte:

```fuga clean value="0.12"
(format "{:.2}" 0.125)
```

```fuga clean value="2"
(format "{:.0}" 2.5)
```

```fuga clean value="0.38"
(format "{:.2}" 0.375)
```

Es zählt der genaue Wert: Die `Float` zu 0.15 liegt etwas über der Mitte, die zu 0.35 etwas darunter:

```fuga clean value="0.2"
(format "{:.1}" 0.15)
```

```fuga clean value="0.3"
(format "{:.1}" 0.35)
```

## Modell

```python
def rounded_to(x, places):
    """The nearest whole number to the exact value of |x| * 10**places, at a tie the even one."""
    num, den = abs(x).as_integer_ratio()
    d, rest = divmod(num * 10**places, den)
    return d + (2 * rest > den or 2 * rest == den and d % 2)
```
