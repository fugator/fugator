---
type: rule
id: NUM-14
title: "Der Rest"
status: proposed
decisions:
  - "[[ADR-0020]]"
---
# NUM-14 Der Rest

> Der Rest, den `mod` mit zwei `Int` ergibt, ist null oder hat das Vorzeichen der geteilten Zahl.

Ein Rest ist, was von der geteilten Zahl übrig bleibt, wenn man ein ganzes Vielfaches des Teilers abzieht; sein Betrag ist kleiner als der des Teilers. Mit dem Vorzeichen steht fest, welcher es ist. Es ist der Rest zur Division nach [[NUM-13]]: `(+ (* 2 (/ -7 2)) (mod -7 2))` ergibt wieder −7.

```fuga clean value=1
(mod 7 2)
```

```fuga clean value=-1
(mod -7 2)
```

```fuga clean value=1
(mod 7 -2)
```

```fuga clean value=-1
(mod -7 -2)
```

```fuga clean value=-1
(mod -1 4)
```

```fuga clean value=0
(mod -6 3)
```

```fuga clean value=-7
(+ (* 2 (/ -7 2)) (mod -7 2))
```

Wer im Kreis zählt und keinen negativen Rest will, nimmt dafür einen Operator der Bibliothek, etwa `at` mit `:edge :wrap` (in der Richtung entschieden in `ne-abschluss.md` 6.2). Was `mod` mit einem `Float` ergibt, sagt diese Regel nicht; das Modell hält dort an den Signaturen an:

```fuga clean open=signatures
(mod 0.5 0.25)
```

```fuga clean open=signatures
(mod 7 0.5)
```

## Modell

```python
def rest(a, b):
    """What is left of a once b went into it as often as / says (NUM-13): zero or with the sign of a."""
    return a - b * toward_zero(a, b)
```
