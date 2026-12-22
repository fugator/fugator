---
type: rule
id: MATH-27
title: "`smoothstep`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-27 `smoothstep`

> `(smoothstep a b x)` ist `(* (* t t) (- 3.0 (* 2.0 t)))` mit `t` gleich `(clamp (/ (- x a) (- b a)) 0.0 1.0)`, für drei `Float`.

Satz N22 zu P9 ([[ADR-0107]]), die Formel von WGSL, mit fester Folge der Rundung: Jede Grundrechenart rundet nach [[NUM-11]]. SZ-16 lässt so einen Strich in 0.4 Sekunden wachsen; ein Strich, der 0.1 Sekunden alt ist, steht bei:

```fuga clean value=0.15625
(smoothstep 0 0.4 0.1)
```

```fuga clean value=0.5
(smoothstep 0 0.4 0.2)
```

```fuga clean value=1.0
(smoothstep 0 0.4 0.5)
```

Liegt `a` über `b`, fällt die Kante; 17-rauch und 26-schwarm schreiben `(smoothstep radius 0.0 d)`, eine Wirkung, die in der Mitte 1 ist und am Rand 0:

```fuga clean value=0.84375
(smoothstep 1.0 0.0 0.25)
```

Ein Zahlliteral ohne Punkt ist eine `Float` ([[NUM-08]]), auch über einen Namen ([[TYPE-02]]); ein `Int` aus einem Ausdruck ist `E-TYP-09`:

```fuga clean value=1.0
(let [n 1] (smoothstep 0.0 1.0 n))
```

```fuga finding=E-TYP-09@1
(let [n (floor-int 1.5)] (smoothstep 0.0 1.0 n))
```

```fuga finding=E-AUFRUF-01@1
(smoothstep 0.0 1.0)
```

## Modell

```python
TYPERS['smoothstep'] = lambda node, t: floats('smoothstep', node, t, 3)


@form('smoothstep')
def eval_smoothstep(node, env, run):
    a, b, x = library_values('smoothstep', node, env, run)
    if a == b:
        return step_at(a, x)
    t = f_clamp(f_over(f_minus(x, a), f_minus(b, a)), 0.0, 1.0)
    return f_times(f_times(t, t), f_minus(3.0, f_times(2.0, t)))
```
