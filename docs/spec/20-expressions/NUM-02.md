---
type: rule
id: NUM-02
title: "Float in binary32"
status: proposed
decisions:
  - "[[ADR-0017]]"
---
# NUM-02 `Float` in binary32

> `Float` ist eine Gleitkommazahl im Format binary32 nach IEEE 754, auf der CPU wie auf der GPU.

`0.1` ist in binary32 nicht genau darstellbar; das Literal steht für die nächste Zahl ([[NUM-10]]). Das Modell zeigt einen `Float` mit den Stellen, die Python braucht, um dieselbe Zahl in 64 Bit zu schreiben.

```fuga clean value=0.10000000149011612
0.1
```

In binary32 ergibt `(+ 0.1 0.2)` dieselbe Zahl wie das Literal `0.3`; in 64 Bit nicht. Das ist ein Zufall der Rundung und kein Gesetz: `(* 0.1 0.1)` ist eine andere Zahl als `0.01`.

```fuga clean value=0.30000001192092896
(+ 0.1 0.2)
```

```fuga clean value=0.30000001192092896
0.3
```

```fuga clean value=0.010000000707805157
(* 0.1 0.1)
```

```fuga clean value=0.009999999776482582
0.01
```

Auch die kleinsten Zahlen gibt es auf der CPU (auf der GPU dürfen sie null werden), ebenso die größte:

```fuga clean value=1.401298464324817e-45
0.000000000000000000000000000000000000000000001
```

```fuga clean value=3.4028234663852886e+38
340282346638528859811704183484516925440.0
```

## Modell

Eine Zahl in binary32 ist ein Vielfaches von 2⁻¹⁴⁹, und die Bitmuster der nicht negativen Zahlen sind nach ihrer Größe geordnet. `scaled` gibt zu einem Bitmuster ohne Vorzeichen den Wert mal 2¹⁴⁹, als ganze Zahl.

```python
INFINITY = 0x7F800000                     # the bits of +infinity in binary32


def scaled(bits):
    """The binary32 number with these bits (sign clear), times 2**149, as an integer; infinity counts as 2**128."""
    exponent, fraction = bits >> 23, bits % 2**23
    return fraction if exponent == 0 else (fraction + 2**23) * 2**(exponent - 1)
```
