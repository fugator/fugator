---
type: rule
id: MATH-09
title: "`sin`, `cos` und `tan`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-09 `sin`, `cos` und `tan`

> `(sin x)`, `(cos x)` und `(tan x)` sind Sinus, Kosinus und Tangens der `Float` `x` im Bogenmaß, als `Float`.

Satz N8 zu Karte 1 und W1 ([[ADR-0107]]), mit der Antwort A der Karte 1: „A: Bogenmaß, Kreis in Umdrehungen“. Welches Bit herauskommt, sagt [[NUM-20]]. 0.42 ist ungefähr der Winkel von 24°, um den SZ-12 die Schildkröte dreht:

```fuga clean value=0.4077604413032532
(sin 0.42)
```

```fuga clean value=[0.4077604413032532|-0.9130889177322388]
(let [w 0.42 v (vec2 (sin w) (- 0.0 (cos w)))] [v.x v.y])
```

```fuga clean value=0.07870171219110489
(tan (* pi (/ 1200.0 48000.0)))
```

Ein Zahlliteral ohne Punkt ist dort eine `Float` ([[NUM-08]]), auch wenn ein `let` es an einen Namen bindet ([[TYPE-02]]); ein `Int`, der es durch seinen Ausdruck ist, ist `E-TYP-09` ([[NUM-05]]):

```fuga clean value=0.8414709568023682
(sin 1)
```

```fuga clean value=0.5403022766113281
(let [n 1] (cos n))
```

```fuga finding=E-TYP-09@1
(let [n (floor-int 2.5)] (sin n))
```

```fuga finding=E-TYP-09@1
(sin true)
```

Über Vektoren rechnen sie nicht (P3), und eine Sammlung, wo ein Element erwartet wird, ist `E-TYP-06` ([[COLL-03]]):

```fuga finding=E-TYP-09@1
(sin (vec2 0.0 1.0))
```

```fuga finding=E-TYP-06@1
(sin (list 0.0 1.0))
```

```fuga finding=E-AUFRUF-01@1
(cos 0.0 1.0)
```

Ein `fn`, den niemand ruft, rechnet nichts; der Prüfer gibt seinem Parameter den Typ `Float`:

```fuga clean value=1
(let [f (fn [x] (tan x))]
  1)
```

Mit `cos`:

```fuga clean value=1.0
(cos 0.0)
```

## Modell

```python
import math

for head in ('sin', 'cos', 'tan'):
    fixed_name(head, (FLOAT,), FLOAT)


def angle_function(head, x):
    if not math.isfinite(x):
        return math.nan                                   # MATH-52
    def value(one):
        c, s = circle(fixed(abs(x), one), one)
        return {'cos': c, 'sin': s, 'tan': s * one // c}[head]
    exact = exactly_rounded(value)
    return exact if head == 'cos' else sign_of(x) * exact


@form('sin')
@form('cos')
@form('tan')
def eval_angle_function(node, env, run):
    head = node.items[0].text
    return angle_function(head, *library_values(node, env, run))
```
