---
type: rule
id: MATH-23
title: "`rotate`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-23 `rotate`

> `(rotate v a)` dreht den `Vec2` `v` um den Winkel `a` im Bogenmaß von der x-Achse zur y-Achse, zu x·cos a − y·sin a und x·sin a + y·cos a, jedes Produkt und jede Summe einzeln gerundet.

Satz N18 zu Karte 1 und P6 ([[ADR-0107]]), mit der Antwort A der Karte 1. In der Welt der Kamera ohne Angabe dreht es gegen den Uhrzeigersinn, weil y dort nach oben zeigt ([[ADR-0094]] Z5); ohne verschmolzenes Multiplizieren, wie [[LIB-36]]. `cos` und `sin` geben ihr genaues Ergebnis, gerundet ([[NUM-20]]). Wer mit `cycle` dreht, schreibt `(* tau (cycle now d))`.

```fuga clean value=[-4.371138828673793e-08|1.0]
(let [v (rotate (vec2 1.0 0.0) (/ pi 2.0))] [v.x v.y])
```

```fuga clean value=[0.5403022766113281|0.8414709568023682]
(let [v (rotate (vec2 1.0 0.0) 1)] [v.x v.y])
```

```fuga clean value=[0.09756803512573242|2.233938217163086]
(let [v (rotate (vec2 1.0 2.0) 0.42)] [v.x v.y])
```

```fuga finding=E-TYP-09@1
(rotate (vec3 1.0 0.0 0.0) 0.5)
```

```fuga finding=E-AUFRUF-01@1
(rotate (vec2 1.0 0.0))
```

## Modell

```python
TYPERS['rotate'] = lambda node, t: typed_call('rotate', node, t, (VEC2, FLOAT), VEC2)


@form('rotate')
def eval_rotate(node, env, run):
    v, a = library_values('rotate', node, env, run)
    x, y = components(v)
    c, s = angle_function('cos', a), angle_function('sin', a)
    return Vector((f_minus(f_times(x, c), f_times(y, s)), f_plus(f_times(x, s), f_times(y, c))))
```
