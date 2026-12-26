---
type: rule
id: DRAW-80
title: "Felder an den Griffen"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-80 Felder an den Griffen

> Ein Feld aus `Float`, einem Vektor oder `Color` außer `pos` hat an den Ankern eines Stücks deren Werte und an den Griffen die Werte bei einem und bei zwei Dritteln zwischen ihnen plus dasselbe δ, das die Summe der Quadrate seiner Abweichungen über die Eckpunkte des Abschnitts am kleinsten macht, und ohne Eckpunkt dazwischen 0.

Satz N66 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]], F16). Ein Vektor oder eine `Color` je Komponente. Das Beispiel des Nachtrags: das Stück aus [[DRAW-73]] mit `Breit` und den Breiten 0.1, 0.3 und 0.1. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 12. An den Griffen ist die Breite etwa 0.3667 = 0.1 + 0.2/0.75, und bei t = 1/2 ist sie 0.3, die des mittleren Eckpunkts:

```pycon
>>> k = run_ticks(read('''(defrecord Breit (pos Vec2) (width Float))
... (fit-curve [(Breit :pos (vec2 0.0 0.0) :width 0.1) (Breit :pos (vec2 1.0 1.0) :width 0.3) (Breit :pos (vec2 2.0 0.0) :width 0.1)] :tolerance 0.1)'''), 1, ())[0][0]
>>> [show_value(dict(v.fields)['width']) for v in k.vertices], show_value(dict(point_on(k.vertices, 0.5).fields)['width'])
(['0.10000000149011612', '0.36666667461395264', '0.36666667461395264', '0.10000000149011612'], '0.30000001192092896')
```

Ohne Eckpunkt dazwischen ist δ 0: Die Farbe geht von Rot nach Blau, an den Griffen bei einem und zwei Dritteln.

```pycon
>>> k = run_ticks(read('''(defrecord Bunt (pos Vec2) (color Color))
... (fit-curve [(Bunt :pos (vec2 0.0 0.0) :color (rgb 1.0 0.0 0.0)) (Bunt :pos (vec2 1.0 0.0) :color (rgb 0.0 0.0 1.0))] :tolerance 0.1)'''), 1, ())[0][0]
>>> [show_value(dict(v.fields)['color']) for v in k.vertices]
['(1.0 0.0 0.0 1.0)', '(0.6666666269302368 0.0 0.3333333432674408 1.0)', '(0.3333333134651184 0.0 0.6666666865348816 1.0)', '(0.0 0.0 1.0 1.0)']
```

Liegen alle Eckpunkte zwischen den Ankern in `Float` an einem Ende des Wegs, bei u = 0 oder u = 1, hängt die Summe nicht von δ ab, die Rechnung aus P22 in [[ADR-0094]] teilt 0 durch 0, und δ ist 0 ([[FINITE-25]]). Hier ist der letzte Weg, 0.0000001, kleiner als die halbe Stelle von 4.0 in binary32; der Weg bis zum mittleren Eckpunkt ist darum der ganze, und sein u ist 1:

```pycon
>>> k = run_ticks(read('''(defrecord Breit (pos Vec2) (width Float))
... (fit-curve [(Breit :pos (vec2 0.0 0.0) :width 0.1) (Breit :pos (vec2 4.0 0.0) :width 0.3) (Breit :pos (vec2 4.0 0.0000001) :width 0.1)] :tolerance 0.1)'''), 1, ())[0][0]
>>> [show_value(dict(v.fields)['width']) for v in k.vertices]
['0.10000000149011612', '0.10000000149011612', '0.10000000149011612', '0.10000000149011612']
```

Das Feld `pos` hat an den Griffen deren Lagen ([[DRAW-76]]), dieselben wie in [[DRAW-73]] ohne Record:

```pycon
>>> k = run_ticks(read('''(defrecord Breit (pos Vec2) (width Float))
... (fit-curve [(Breit :pos (vec2 0.0 0.0) :width 0.1) (Breit :pos (vec2 1.0 1.0) :width 0.3) (Breit :pos (vec2 2.0 0.0) :width 0.1)] :tolerance 0.1)'''), 1, ())[0][0]
>>> [show_value(dict(v.fields)['pos']) for v in k.vertices]
['(0.0 0.0)', '(1.3333333730697632 1.3333333730697632)', '(0.6666666269302368 1.3333333730697632)', '(2.0 0.0)']
```

Ein Eckpunkt dazwischen zählt mit seinem u, auch wo er nicht in der Mitte des Wegs liegt: (1, 1) liegt auf dem Weg von (0, 0) nach (3, 0) bei u ≈ 0.387, und an beiden Griffen ist die Breite dann etwa 0.3809:

```pycon
>>> k = run_ticks(read('''(defrecord Breit (pos Vec2) (width Float))
... (fit-curve [(Breit :pos (vec2 0.0 0.0) :width 0.1) (Breit :pos (vec2 1.0 1.0) :width 0.3) (Breit :pos (vec2 3.0 0.0) :width 0.1)] :tolerance 10.0)'''), 1, ())[0][0]
>>> [show_value(dict(v.fields)['width']) for v in k.vertices]
['0.10000000149011612', '0.38090628385543823', '0.38090628385543823', '0.10000000149011612']
```

Jedes Stück für sich, über die Eckpunkte seines Abschnitts: Die Welle aus [[DRAW-78]] mit den Breiten 1, 2, 3, 2 und 1 wird drei Stücke. Nur das mittlere hat einen Eckpunkt dazwischen, (2, 0) mit der Breite 3 bei u = 1/2; dort ist δ = (3 − 2)·0.75/0.5625 = 4/3, bei den beiden anderen 0:

```pycon
>>> k = run_ticks(read('''(defrecord Breit (pos Vec2) (width Float))
... (fit-curve [(Breit :pos (vec2 0.0 0.0) :width 1.0) (Breit :pos (vec2 1.0 1.0) :width 2.0) (Breit :pos (vec2 2.0 0.0) :width 3.0)
...             (Breit :pos (vec2 3.0 -1.0) :width 2.0) (Breit :pos (vec2 4.0 0.0) :width 1.0)] :tolerance 0.05)'''), 1, ())[0][0]
>>> [show_value(dict(v.fields)['width']) for v in k.vertices]
['1.0', '1.3333333730697632', '1.6666667461395264', '2.0', '3.3333334922790527', '3.3333334922790527', '2.0', '1.6666666269302368', '1.3333332538604736', '1.0']
```

## Modell

```python
def handles(section, us, piece):
    """The two handles of the piece: at their places; for a record with the fields of DRAW-80 and DRAW-81."""
    first = section[0]
    if not isinstance(first, Record):
        return [Vector(piece[1]), Vector(piece[2])]
    out = []
    for n in (0, 1):
        out.append(Record(first.name, tuple(
            (name, Vector(piece[n + 1]) if name == 'pos' else handle_values(section, us, name)[n] if along(value) else value)
            for name, value in first.fields)))
    return out


def handle_values(section, us, name):
    """The values of a field at the two handles; of a vector or a Color component by component."""
    values = [dict(v.fields)[name] for v in section]
    first, *_ = values
    if components(first) is None:
        return handle_numbers(values, us)
    pairs = [handle_numbers(list(cs), us) for cs in zip(*map(components, values))]
    return like(first, [b for b, _ in pairs]), like(first, [c for _, c in pairs])


def handle_numbers(values, us):
    wa, wd = values[0], values[-1]
    lb = f_add(wa, f_div(f_sub(wd, wa), 3.0))
    lc = f_add(wa, f_div(f_mul(2.0, f_sub(wd, wa)), 3.0))
    num = den = 0.0
    for w, u in zip(values[1:-1], us[1:-1]):
        ws = weights(u)
        g = f_add(ws[1], ws[2])
        num = f_add(num, f_mul(f_sub(w, weighted(ws, [wa, lb, lc, wd])), g))
        den = f_add(den, f_mul(g, g))
    delta = f_div(num, den)
    if not math.isfinite(delta):
        delta = 0.0                                      # also without a vertex between (FINITE-25)
    return f_add(lb, delta), f_add(lc, delta)
```
