---
type: rule
id: LIB-21
title: "`floor`, `ceil` und `round` bleiben bei `Float`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-21 `floor`, `ceil` und `round` bleiben bei `Float`

> `floor`, `ceil` und `round` geben zu einer `Float` die größte ganze Zahl nicht über ihr, die kleinste nicht unter ihr und die nächste, als `Float`.

Satz N21, die Antwort A auf Karte 2 ([[ADR-0088]]), „wie auf der GPU“. Darum behält eine Null das Vorzeichen ihres Arguments, wie es `floor`, `ceil` und `round` in WGSL nach IEEE 754 tun; das sagt die Karte, nicht der Satz.

```fuga clean value=2.0
(floor 2.7)
```

```fuga clean value=-3.0
(floor -2.5)
```

```fuga clean value=4.0
(round 3.5)
```

```fuga clean value=-0.0
(ceil -0.5)
```

```fuga clean value=30000001024.0
(floor 30000000000.0)
```

```fuga clean value=0.25
(let [x 2.25] (- x (floor x)))
```

```fuga clean value=3.0
(let [n (min 4 (floor (/ 20.0 8.0)))] (+ n 1))
```

```fuga finding=E-AUFRUF-01@1
(floor 1.5 2.5)
```

## Modell

```python
SCALAR['floor'] = lambda x: zero_with_sign(float(math.floor(x)), x)
SCALAR['ceil'] = lambda x: zero_with_sign(float(math.ceil(x)), x)
SCALAR['round'] = lambda x: zero_with_sign(float(nearest_int(x)), x)
```
