---
type: rule
id: FADE-17
title: "Das Mittel in der Folge der Zweige"
status: decided
decisions:
  - "[[ADR-0070]]"
---
# FADE-17 Das Mittel in der Folge der Zweige

> Das gewichtete Mittel ist der Wert des ersten Zweigs, der läuft, und mit jedem weiteren in der Folge im Text `(lerp m v (/ g s))`, mit m dem Mittel bisher, v dem Wert und g dem Gewicht des Zweigs und s der Summe der Gewichte bis zu ihm.

Aus P1 ([[ADR-0070]]), eine Lesart von „Umschreibung auf `if` pro Zweig und `lerp`“ ([[FADE-15]]): `lerp` mischt zwei Werte, und für mehr Zweige braucht es eine Kette. Das ist Σ g · v / Σ g; die Gewichte müssen sich dafür nicht zu 1 summieren. `d` ist `(A)` in den Ticks 1 und 2, `(B)` in 3 und 4 und `(C)` ab 5. Mit `:time 0.06666667` ist jeder Schritt in `main` 0.25 ([[FADE-32]]); im fünften Tick haben alle drei Fälle das Gewicht 0.25, geteilt durch die Summe je 0.3333333432674408, und das Mittel ist erst `(lerp 1.0 2.0 0.5)` = 1.5, dann `(lerp 1.5 4.0 0.3333333432674408)`:

```fuga clean value=1.0,1.0,1.25,1.5,2.3333332538604736,4.0,4.0
(defenum Drei (A) (B) (C))
(let [t (+ (prev t 0) 1)
      d (if (< t 3) (A) (if (< t 5) (B) (C)))]
  (xfade d :time 0.06666667 ((A) 1.0) ((B) 2.0) ((C) 4.0)))
```

In umgekehrter Folge der Zweige ist es hier dasselbe; in anderen Fällen können die letzten Bits anders sein:

```fuga clean value=1.0,1.0,1.25,1.5,2.3333332538604736,4.0,4.0
(defenum Drei (A) (B) (C))
(let [t (+ (prev t 0) 1)
      d (if (< t 3) (A) (if (< t 5) (B) (C)))]
  (xfade d :time 0.06666667 ((C) 4.0) ((B) 2.0) ((A) 1.0)))
```

## Modell

```python
def mean(made, typ, node, env, run):
    """The weighted mean of the branches that ran, (value, weight) in the order of the text, at their type."""
    m, total = made[0]
    for v, g in made[1:]:
        total = apply_operator('+', [total, g])
        m = interpolated(typ, m, v, apply_operator('/', [g, total]), node, env, run)
    return m
```
