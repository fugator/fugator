---
type: rule
id: MATH-32
title: "Die Ecken um `p`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-32 Die Ecken um `p`

> Die Ecken um `p` sind die Punkte, deren Komponenten `(floor c)` oder `(+ (floor c) 1.0)` zur Komponente `c` von `p` sind, und `f` ist `(fract p)`.

Satz N27 zu P10 ([[ADR-0107]]). Die Ecken sind `Float`, damit kein Umwandeln in `Int` an seine Grenze stößt ([[LIB-25]]); `floor` und `fract` rechnen nach [[LIB-21]] und [[LIB-23]]. Das Modell zählt die Ecken nach einem Tupel aus 0 für `(floor c)` und 1 für eins mehr, die Komponente x zuerst:

```pycon
>>> corners(Vector((0.25, -1.5)))
([0.0, -2.0], {(0, 0): [0.0, -2.0], (0, 1): [0.0, -1.0], (1, 0): [1.0, -2.0], (1, 1): [1.0, -1.0]})
```

An einem Gitterpunkt ist `f` null, und jede Ecke außer `p` selbst hat das Gewicht 0 ([[MATH-35]]); ihr Wert ist 0 ([[MATH-34]]):

```fuga clean value=0.0
(noise2 (vec2 0.0 0.0))
```

```fuga clean value=0.0
(noise2 (vec2 3.0 -7.0))
```

```fuga clean value=0.0
(noise3 (vec3 0.0 0.0 0.0))
```

An manchen Gitterpunkten kommt −0.0 heraus, das gleich 0.0 ist ([[NUM-17]]):

```fuga clean value=-0.0
(noise2 (vec2 -20.0 2.0))
```

## Modell

```python
def corners(p):
    lows = [SCALAR['floor'](c) for c in components(p)]
    return lows, {k: [f_plus(low, 1.0) if b else low for low, b in zip(lows, k)]
                  for k in itertools.product((0, 1), repeat=len(lows))}
```
