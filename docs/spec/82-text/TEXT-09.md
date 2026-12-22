---
type: rule
id: TEXT-09
title: "Die Ziffern einer `Float`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-09 Die Ziffern einer `Float`

> Der Text einer `Float` ist die Zahl mit den wenigsten gültigen Ziffern, die als `Float` gelesen sie ergibt, unter diesen die nächste und bei zwei gleich nahen die mit gerader letzter Ziffer.

Satz N13 zu P4 ([[ADR-0112]]): So liest [[READ-06]] den Text wieder als dieselbe `Float`, und jede Engine schreibt dieselben Ziffern.

```fuga clean value="0.1"
(str 0.1)
```

```fuga clean value="0.3"
(str (+ 0.1 0.2))
```

```fuga clean value="0.33333334"
(str (/ 1.0 3.0))
```

Die `Float` hier ist 123456792; acht gültige Ziffern genügen:

```fuga clean value="123456790.0"
(str 123456789.0)
```

2097152.3 liegt gleich nahe; die 2 ist gerade:

```fuga clean value="2097152.2"
(str 2097152.25)
```

```fuga clean value="2097152.8"
(str 2097152.75)
```

Lesen sich zwei Zahlen mit gleich vielen Ziffern als derselbe `Float`, hier 1028153.93 und 1028153.94, ist es die nähere:

```fuga clean value="1028153.94"
(str 1028153.9375)
```

Unter denen mit gleich vielen Ziffern ist es die nächste, nicht die erste, die passt:

```fuga clean value="16777216.0"
(str 16777216.0)
```

## Modell

```python
def shortest(x):
    """The fewest digits d with d * 10**p read as the Float x > 0, and p: with n digits only the two numbers around the
    exact value can be the nearest."""
    num, den = x.as_integer_ratio()
    p = len(str(num))                                    # x < 10**p
    while True:
        p -= 1
        up, down = 10**max(p, 0), 10**max(-p, 0)         # d * 10**p is d * up / down
        below = den * up
        low, rest = divmod(num * down, below)
        found = [d for d in (low, low + 1) if nearest(d * up, down) == nearest(num, den)]
        if found:
            return min(found, key=lambda d: (rest if d == low else below - rest, d % 2)), p
```
