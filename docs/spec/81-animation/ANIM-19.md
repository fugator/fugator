---
type: rule
id: ANIM-19
title: "Ein Stück aus den Steigungen"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-19 Ein Stück aus den Steigungen

> Ein Abschnitt von Schlüssel a bis Schlüssel d wird ein Stück mit den Griffen b = a + m_a·(Δ/3) und c = d − m_d·(Δ/3), je Feld aus `Float`, Vektoren und `Color` und je Komponente einzeln gerundet, mit Δ = `(seconds (- d.t a.t))` und den Steigungen m_a und m_d.

Satz N40 ([[ADR-0105]], F8). Ein Drittel der Spanne mal der Steigung: So hat das Stück an seinen Ankern die Steigung der Aufnahme. (0 s, 0), (1 s, 1), (2 s, 2), (3 s, 3) mit `e` = 0.1 geben ein Stück, Griffe 1.0 und 2.0, eine gerade Bewegung:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> fit = lambda keys, e: run_ticks(read(wert + f'(fit-anim (list {keys}) :tolerance {e})'), 1, ())[0][0]
>>> vs = lambda a: [dict(k.fields)['v'] for k in a.keys]
>>> vs(fit('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 1.0) (Wert :t (seconds 2) :v 2.0) (Wert :t (seconds 3) :v 3.0)', 0.1))
[0.0, 1.0, 2.0, 3.0]
```

Je Komponente eines Vektors:

```pycon
>>> flug = '''(defrecord Flug (t Duration) (pos Vec2))
... (fit-anim (list (Flug :t (seconds 0) :pos (vec2 0.0 0.0)) (Flug :t (seconds 3) :pos (vec2 3.0 -6.0))) :tolerance 0.1)'''
>>> [show_value(dict(k.fields)['pos']) for k in run_ticks(read(flug), 1, ())[0][0].keys]
['(0.0 0.0)', '(1.0 -2.0)', '(2.0 -4.0)', '(3.0 -6.0)']
```

## Modell

```python
def anim_piece(ks, ms, i, j):
    """The piece from ks[i] to ks[j] with the slopes ms: a, b, c and d."""
    a, d = ks[i], ks[j]
    third = f_div(in_seconds(time_value('-', key_time(d), key_time(a))), 3.0)
    na, nd = along_numbers(a), along_numbers(d)
    b = with_numbers(a, {n: tuple(f_add(x, f_mul(m, third)) for x, m in zip(na[n], ms[i][n])) for n in na})
    c = with_numbers(a, {n: tuple(f_sub(x, f_mul(m, third)) for x, m in zip(nd[n], ms[j][n])) for n in nd})
    return a, b, c, d


def along_numbers(key):
    """name -> the numbers of each field from Float, a vector or a Color, in the order of the fields."""
    return {name: (value,) if isinstance(value, float) else components(value) for name, value in key.fields if along(value)}
```
