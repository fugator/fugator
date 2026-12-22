---
type: rule
id: MATH-20
title: "`unit-circle`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-20 `unit-circle`

> `(unit-circle u)` ist `(vec2 (cos w) (sin w))` mit w gleich `(* tau u)`, für eine `Float` `u` als Anteil einer Umdrehung.

Satz N15 zu Karte 1 ([[ADR-0107]]), mit der Antwort A der Karte 1: Wer einen Kreis meint, schreibt einen Anteil, wie `cycle` ihn gibt ([[TIME-12]]) und wie `random` ihn gibt. 26-schwarm streut die Vögel mit `(unit-circle (random i))` in jede Richtung. `cos` und `sin` geben ihr genaues Ergebnis, gerundet ([[NUM-20]]); weil `tau` nicht genau 2π ist ([[MATH-08]]), ist `(unit-circle 0.25)` nicht genau (0, 1):

```fuga clean value=[-4.371138828673793e-08|1.0]
(let [v (unit-circle 0.25)] [v.x v.y])
```

```pycon
>>> [show_value(v) for v, _ in run_ticks(read('(* 0.1 (unit-circle (random 1)))'), 2, ())]
['(-0.0681772530078888 -0.07315642386674881)', '(0.09836899489164352 0.017987225204706192)']
```

```fuga finding=E-TYP-09@1
(unit-circle (vec2 1.0 0.0))
```

## Modell

```python
TYPERS['unit-circle'] = lambda node, t: typed_call('unit-circle', node, t, (FLOAT,), VEC2)


@form('unit-circle')
def eval_unit_circle(node, env, run):
    (u,) = library_values('unit-circle', node, env, run)
    w = f_times(TAU, u)
    return Vector((angle_function('cos', w), angle_function('sin', w)))
```
