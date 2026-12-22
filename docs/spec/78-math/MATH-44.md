---
type: rule
id: MATH-44
title: "Der neue Farbton"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-44 Der neue Farbton

> Der neue Farbton H′ ist H + 6·`(fract k)`, weniger 6, wenn das 6 oder mehr ist.

Satz N39 zu Karte 1, Karte 3 und P17 ([[ADR-0107]]), mit den Antworten A beider Karten: k zählt als Anteil einer Umdrehung über `fract` ([[LIB-23]]). Eine ganze Umdrehung dreht wie keine, und −0.1 dreht wie 0.9. Die Farbe kommt dabei bis auf die Rundung der Zwischenschritte zurück, reines Rot genau, das Blau (0.2, 0.4, 1.0) in zwei Kanälen um eine letzte Stelle daneben:

```fuga clean value=[1.0|0.0|0.0|1.0]
(let [c (shift-hue (rgb 1 0 0) 1.0)] [c.r c.g c.b c.a])
```

```fuga clean value=[0.19999998807907104|0.3999999761581421|1.0|1.0]
(let [c (shift-hue (rgb 0.2 0.4 1.0) 1.0)] [c.r c.g c.b c.a])
```

```fuga clean value=true
(= (shift-hue (rgb 1 0 0) -0.1) (shift-hue (rgb 1 0 0) 0.9))
```

Über 6 hinaus beginnt der Farbton wieder bei 0: Ein Pink mit H = 5.5, um eine Viertelumdrehung gedreht, wird Gelb.

```fuga clean value=[1.0|1.0|0.0|1.0]
(let [c (shift-hue (rgb 1.0 0.0 0.5) 0.25)] [c.r c.g c.b c.a])
```

## Modell

```python
def turned(h, k):
    h = f_plus(h, f_times(6.0, SCALAR['fract'](k)))
    return f_minus(h, 6.0) if h >= 6.0 else h
```
