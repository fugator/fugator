---
type: rule
id: NUM-11
title: "Rechnen mit Float auf der CPU"
status: decided
decisions:
  - "[[ADR-0017]]"
---
# NUM-11 Rechnen mit `Float` auf der CPU

> Auf der CPU rechnen die Grundrechenarten mit `Float` nach IEEE 754 in binary32, gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle.

Jede Grundrechenart rundet ihr genaues Ergebnis einmal, bei Gleichstand zur geraden letzten Stelle. `0.3` minus `0.1` liegt in binary32 genau zwischen zwei Zahlen; 1 plus 2⁻²⁴ ebenso, einmal nach unten, einmal nach oben.

```fuga clean value=0.20000001788139343
(- 0.3 0.1)
```

```fuga clean value=1.0
(+ 1.0 0.000000059604644775390625)
```

```fuga clean value=1.000000238418579
(+ 1.0000001192092896 0.000000059604644775390625)
```

```fuga clean value=0.25
(* 0.5 0.5)
```

```fuga clean value=0.3333333432674408
(/ 1.0 3.0)
```

```fuga clean value=0.10000000149011612
(/ 0.1 1.0)
```

Auch das Vorzeichen einer Null folgt IEEE 754: −0.0 hat andere Bits als 0.0.

```fuga clean value=-0.0
(* -0.5 0.0)
```

```fuga clean value=-0.0
(/ 0.0 -1.0)
```

Durch 0.0 geteilt ergibt sich nach IEEE 754 Unendlich oder NaN ([[NUM-22]]):

```fuga clean value=inf
(/ 1.0 0.0)
```

Auf der GPU gilt für die Genauigkeit der Rechnungen, was WGSL zusagt; der Satz legt nur die CPU fest. Ein Literal hat auf beiden denselben Wert, weil der Compiler es einmal umwandelt, und ein `Float`, der von der CPU zur GPU geht, behält seine Bits.

## Modell

```python
import math


def float_result(x):
    """x, computed in binary64 from two Floats, rounded to binary32; for +, -, * and / rounding twice gives the same bits (53 >= 2 * 24 + 2);
    every NaN is the same (NUM-24)."""
    return rounded(*abs(x).as_integer_ratio(), math.copysign(1.0, x) == -1.0) if math.isfinite(x) else x if x == x else math.nan
```
