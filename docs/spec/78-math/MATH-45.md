---
type: rule
id: MATH-45
title: "Die gedrehten Kanäle"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-45 Die gedrehten Kanäle

> Der Kanal mit der Zahl n, 5 für r, 3 für g und 1 für b, ist M − C·`(clamp (min q (- 4.0 q)) 0.0 1.0)`, mit q = n + H′, weniger 6, wenn das 6 oder mehr ist.

Satz N40 zu Karte 3 ([[ADR-0107]]), mit der Antwort A der Karte 3: die Formel der Umwandlung von HSV in RGB, mit M als Hellwert und C als Spanne. Jeder Kanal liegt zwischen m und M, unten bis auf die Rundung. Bei Rot, um 0.1 gedreht, ist H′ 0.6: Für r ist q 5.6 und der Kanal M; für g ist q 3.6, und der Kanal ist 1 − 0.4; für b ist q 1.6 und der Kanal m.

```pycon
>>> h = turned(0.0, 0.1)
>>> h, channel_at(5.0, h, 1.0, 1.0), channel_at(3.0, h, 1.0, 1.0), channel_at(1.0, h, 1.0, 1.0)
(0.6000000238418579, 1.0, 0.5999999046325684, 0.0)
```

Ebenso, wo keiner der Kanäle 0 ist; m ist hier 0.25, M 0.75:

```fuga clean value=[0.25|0.75|0.75|1.0]
(let [c (shift-hue (rgb 0.75 0.25 0.25) 0.5)] [c.r c.g c.b c.a])
```

## Modell

```python
def channel_at(n, h, top, spread):
    q = f_plus(n, h)
    q = f_minus(q, 6.0) if q >= 6.0 else q
    return f_minus(top, f_times(spread, f_clamp(SCALAR['min'](q, f_minus(4.0, q)), 0.0, 1.0)))
```
