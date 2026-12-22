---
type: rule
id: ANIM-17
title: "Was `fit-anim` zählt"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-17 Was `fit-anim` zählt

> Ein Schlüssel, dessen `t` nicht größer ist als das des letzten gezählten, zählt für `fit-anim` nicht.

Satz N38 ([[ADR-0105]], P17), wie ein Eckpunkt mit derselben Lage bei `fit-curve` ([[DRAW-74]]): Zwischen zwei Schlüsseln derselben Zeit gäbe es keine Steigung. (0 s, 0), (0 s, 5), (1 s, 1) geben ein Stück von (0 s, 0) bis (1 s, 1) mit den Griffen 0.33333334 und 0.6666666; der zweite Schlüssel zählt nicht, auch ein früherer nach ihm nicht:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> fit = lambda keys, e: run_ticks(read(wert + f'(fit-anim (list {keys}) :tolerance {e})'), 1, ())[0][0]
>>> vs = lambda a: [dict(k.fields)['v'] for k in a.keys]
>>> vs(fit('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 0) :v 5.0) (Wert :t (seconds 1) :v 1.0)', 0.1))
[0.0, 0.3333333432674408, 0.6666666269302368, 1.0]
>>> vs(fit('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 1.0) (Wert :t (seconds 0.5) :v 7.0)', 0.1))
[0.0, 0.3333333432674408, 0.6666666269302368, 1.0]
```

## Modell

```python
def counted_keys(xs):
    out = []
    for k in xs:
        if not out or key_time(k) > key_time(out[-1]):
            out.append(k)
    return out
```
