---
type: rule
id: MATH-20
title: "`unit-circle`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft den Typ; im Lauf rechnet das Modell w und hält an [[NR-77]] an, weil `cos` und `sin` es brauchen."
---
# MATH-20 `unit-circle`

> `(unit-circle u)` ist `(vec2 (cos w) (sin w))` mit w gleich `(* tau u)`, für eine `Float` `u` als Anteil einer Umdrehung.

Satz N15 zu Karte 1 ([[ADR-0107]]), mit der Antwort A der Karte 1: Wer einen Kreis meint, schreibt einen Anteil, wie `cycle` ihn gibt ([[TIME-12]]) und wie `random` ihn gibt. 26-schwarm streut die Vögel mit `(unit-circle (random i))` in jede Richtung. Weil `tau` nicht genau 2π ist ([[MATH-08]]), wäre `(unit-circle 0.25)` unter der Antwort 1 von [[NR-77]] nicht genau (0, 1), sondern (−0.000000043711388, 1.0).

```fuga clean open=NR-77
(unit-circle 0.25)
```

```fuga clean open=NR-77
(* 0.1 (unit-circle (random 1)))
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
    bits_open('cos', node, f_times(TAU, u))
```
