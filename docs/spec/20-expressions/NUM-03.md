---
type: rule
id: NUM-03
title: "Umlaufen"
status: proposed
decisions:
  - "[[ADR-0017]]"
---
# NUM-03 Umlaufen

> Verlässt das genaue Ergebnis einer Grundrechenart mit `Int` den Bereich von −2147483648 bis 2147483647, ist ihr Wert die Zahl in diesem Bereich, die sich davon um ein Vielfaches von 2³² unterscheidet; die Rechnung scheitert nicht.

Der Überlauf läuft um, nach oben wie nach unten, auch beim Multiplizieren, und beim Dividieren in dem einen Fall, in dem es den Bereich verlässt.

```fuga clean value=-2147483648
(+ 2147483647 1)
```

```fuga clean value=2147483647
(- -2147483648 1)
```

```fuga clean value=0
(* 65536 65536)
```

```fuga clean value=-2147479015
(* 46341 46341)
```

```fuga clean value=-2147483648
(/ -2147483648 -1)
```

Ein Zähler läuft nach 2147483647 bei −2147483648 weiter. Bei 48 000 Ticks in der Sekunde geschieht das nach gut 12 Stunden.

```fuga clean value=2147483647,-2147483648,-2147483647
(let [n (+ (prev n 2147483646) 1)]
  n)
```

## Modell

```python
def wrap(n):
    """The number in the range of Int that differs from n by a multiple of 2**32."""
    rest = n % 2**32
    return rest - 2**32 if rest > INT_MAX else rest
```
