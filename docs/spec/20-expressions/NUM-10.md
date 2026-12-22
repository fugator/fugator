---
type: rule
id: NUM-10
title: "Wert eines Literals"
status: decided
decisions:
  - "[[ADR-0017]]"
---
# NUM-10 Wert eines Literals

> Ein Zahlliteral vom Typ `Float` steht für seinen Wert, umgewandelt nach IEEE 754 in binary32, gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle.

Ein Literal steht für die nächste Zahl. Liegt es genau zwischen zwei Zahlen, gilt die mit gerader letzter Stelle: `1.000000059604644775390625` liegt genau zwischen 1 und der nächsten Zahl darüber und wird 1; `1.000000178813934326171875` liegt genau zwischen zwei Zahlen und wird die obere, weil deren letzte Stelle gerade ist.

```fuga clean value=1.0
1.000000059604644775390625
```

```fuga clean value=1.000000238418579
1.000000178813934326171875
```

Gerundet wird einmal, vom genauen Wert aus. Wer erst auf 64 Bit und dann auf 32 Bit rundet, bekommt hier 1.0, weil `1.0000000596046448` in 64 Bit genau auf die Mitte fällt; richtig ist die Zahl darüber.

```fuga clean value=1.0000001192092896
1.0000000596046448
```

Das Vorzeichen bleibt, auch bei der Null:

```fuga clean value=-0.10000000149011612
-0.1
```

```fuga clean value=-0.0
-0.0
```

Ein Literal knapp über der größten Zahl in binary32 wird noch zu ihr gerundet:

```fuga clean value=3.4028234663852886e+38
340282356779733661637539395458142568447.0
```

Ein Zahlliteral vom Typ `Float`, das ab der Mitte zwischen der größten Zahl in binary32 und 2¹²⁸ liegt, wird zu Unendlich gerundet, mit Punkt geschrieben oder ohne; so rundet IEEE 754. Es ist kein Fehler: Was dann geschieht, sagt `ne-abschluss.md` 6.5, im Tick ein gewöhnlicher Wert, als Startwert einer Zelle bei eingeschaltetem Schutz ein Fehler. Das Modell rechnet nicht mit Unendlich und kennt den Schutz an der Island nicht (Kasten `non-finite` in [[20-expressions]]); es hält bei einem solchen Literal an, wo immer es im Text steht, auch in einem Zweig, der nie läuft.

```fuga clean open=non-finite
340282356779733661637539395458142568448.0
```

```fuga clean open=non-finite
(if false 340282356779733661637539395458142568448.0 0.0)
```

```fuga clean open=non-finite
(if true 1.0 340282356779733661637539395458142568448)
```

```fuga clean open=non-finite
(if false (+ 340282356779733661637539395458142568448 0.0) 0.0)
```

## Modell

Gerundet wird mit ganzen Zahlen, genau und langsam: `nearest` sucht das Bitmuster, dessen Wert ([[NUM-02]]) dem genauen Wert am nächsten liegt. Der Prüfer sieht sich jedes Literal an, das er liest, in jedem Zweig, eines ohne Punkt, sobald feststeht, dass es eine `Float` ist (`settle` in [[54-types]]). Wo er den Typ eines Literals ohne Punkt nicht kennt, etwa hinter `:else` an `mean` über einem Raster (Kasten `raster-signatures` in [[67-rasters]]), prüft er es nicht.

```python
import math


def nearest(num, den):
    """The bits of num/den >= 0 rounded by IEEE 754 to binary32: the nearest number, at a tie the even one."""
    low, high = 0, INFINITY
    while high - low > 1:                 # scaled(low) * den <= num * 2**149 < scaled(high) * den, unless beyond
        middle = (low + high) // 2
        if scaled(middle) * den <= num * 2**149:
            low = middle
        else:
            high = middle
    below = num * 2**149 - scaled(low) * den
    above = scaled(high) * den - num * 2**149
    return low if below < above or (below == above and low % 2 == 0) else high


def rounded(num, den, negative, what):
    """The Float for the exact value num/den (num >= 0, den > 0) with its sign; also for NUM-11."""
    bits = nearest(num, den)
    if bits == INFINITY:
        not_modelled('non-finite', f'{what} ergibt Unendlich')
    return math.copysign(scaled(bits) / 2**149, -1.0 if negative else 1.0)


def literal_finite(node, facts):
    """A literal of type Float that rounds to infinity: no error, but the model does not compute with infinity."""
    if nearest(*exact(node.text)[:2]) == INFINITY:
        leave_open(facts, 'non-finite', f'das Literal {node.text} wird zu Unendlich gerundet')
```
