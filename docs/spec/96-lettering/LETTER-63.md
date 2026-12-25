---
type: rule
id: LETTER-63
title: "Genau gerechnet, einmal gerundet"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-63 Genau gerechnet, einmal gerundet

> Jede Lage, Breite und Höhe in einem gesetzten Text ist das genaue Ergebnis aus den Maßen der Schrift, `:size` und `:line`, gerundet zur nächsten `Float`.

Satz N63 aus dem Nachtrag ([[ADR-0161]]). In Schritten gerundet hinge eine Lage davon ab, in welcher Folge man die Breiten der Zeichen addiert. Zehn Zeichen von je 0.1 sind so genau so breit wie zehnmal das, was `0.1` ist, gerundet; nacheinander addiert wären sie breiter:

```fuga clean value=1.0
(let [e (extent (layout "abcdefghij"))] e.x)
```

```fuga clean value=1.0000001192092896
(+ 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.1)
```

Passt eine Zeile in `:width`, entscheidet dieselbe gerundete Breite; ein Text, der so breit sein darf, wie er ist, bricht darum nie:

```fuga clean value=true
(let [breit (extent (layout "abcdefghij"))]
  (= breit (extent (layout "abcdefghij" :width breit.x))))
```

```fuga clean value=Satz[0.10000000149011612|a@-0.10000000149011612/-0.05000000074505806|b@0.0/-0.05000000074505806]
(layout "ab" :size 0.1)
```

## Modell

```python
ONE = 2 ** 300            # every length in a text that is set is a whole number of these parts: a Float is one of 2 ** 149, the product of two one of 2 ** 298


def whole(x):
    """A Float in these parts."""
    return int(math.ldexp(x, 300))


def as_float(n):
    return rounded(abs(n), ONE, n < 0, 'die Lage in einem gesetzten Text')
```
