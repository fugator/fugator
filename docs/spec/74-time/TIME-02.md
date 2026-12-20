---
type: rule
id: TIME-02
title: "Breite der Zeiten"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-02 Breite der Zeiten

> `ShowTime` ist eine ganze Zahl mit Vorzeichen in 128 Bit, `Duration` in 64 Bit.

Satz N59 zu P21 ([[ADR-0088]]), wie v0.2 es schreibt. `ShowTime` hält eine Summe, die eine `Duration` nicht hält:

```fuga clean value=true
(let [t (+ (+ now (seconds 20000000.0)) (seconds 20000000.0))]
  (< now t))
```

```fuga clean value=true
(< (+ (seconds 20000000.0) (seconds 20000000.0)) (seconds 0.0))
```

## Modell

```python
def bits(n, width):
    """The number in the range of a signed integer of this width that differs from n by a multiple of 2**width."""
    rest = n % 2**width
    return rest - 2**width if rest >= 2**(width - 1) else rest


WIDTH = {ShowTime: 128, Duration: 64}
```
