---
type: rule
id: DRAW-76
title: "Ein Abschnitt wird ein Stück"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-76 Ein Abschnitt wird ein Stück

> Ein Abschnitt von Eckpunkt a bis Eckpunkt d wird ein Stück mit den Griffen a + α·t_a und d + β·t_d, mit den Tangenten t_a und t_d und den α und β, die die Summe von |B(u) − p|² über die Eckpunkte p des Abschnitts am kleinsten machen; u ist der Anteil des Wegs von a bis p am Weg von a bis d, entlang der Lagen.

Satz N62 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]]). B ist das Stück nach [[DRAW-09]]; das Verfahren ist das von Philip Schneider ohne seine Newton-Schritte, die u verbessern würden und deren Zahl in die Bits ginge. Die Summe ist am kleinsten, wo ihre Ableitungen nach α und β 0 sind: zwei lineare Gleichungen. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 11. Das Beispiel des Nachtrags: fünf Eckpunkte auf einer Welle, mit der Toleranz 0.5 ein Stück, Griffe etwa (2.4444, 2.4444) und (1.5556, −2.4444):

```pycon
>>> show_value(run_ticks(read('(fit-curve [(vec2 0.0 0.0) (vec2 1.0 1.0) (vec2 2.0 0.0) (vec2 3.0 -1.0) (vec2 4.0 0.0)] :tolerance 0.5)'), 1, ())[0][0])
'curve[(0.0 0.0)|(2.4444432258605957 2.4444432258605957)|(1.5555567741394043 -2.4444432258605957)|(4.0 0.0)]'
```

Die Anteile u nach dem Weg entlang der Lagen, hier mit den Wegen 1, 1 und 2:

```pycon
>>> shares([(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 2.0)])
[0.0, 0.25, 0.5, 1.0]
```

## Modell

```python
def fit_section(ps, i, j, ta, td, e, out):
    """The vertices i to j as one piece, or split at the first with the greatest distance, the front part first (DRAW-78)."""
    places = [place(p) for p in ps[i:j + 1]]
    us = shares(places)
    alpha, beta = handle_lengths(places, us, ta, td)
    piece = (places[0], v_add(places[0], v_mul(ta, alpha)), v_add(places[-1], v_mul(td, beta)), places[-1])
    far = farthest(piece, places, us)
    if far is not None and far[0] > e:
        k = i + far[1]
        fit_section(ps, i, k, ta, toward(ps[k + 1], ps[k - 1]), e, out)
        fit_section(ps, k, j, toward(ps[k - 1], ps[k + 1]), td, e, out)
        return
    out.extend(handles(ps[i:j + 1], us, piece) + [ps[j]])


def shares(places):
    path = [0.0]
    for p, q in zip(places, places[1:]):
        path.append(f_add(path[-1], f_root(v_dot(v_sub(q, p), v_sub(q, p)))))
    return [f_div(s, path[-1]) for s in path]


def handle_lengths(places, us, ta, td):
    """α and β from the two linear equations, sums over the vertices of the section in their order; DRAW-77 where they
    have no single solution or one of them is not above 0."""
    a, d = places[0], places[-1]
    c00 = c01 = c11 = x0 = x1 = 0.0
    for p, u in zip(places, us):
        b0, b1, b2, b3 = weights(u)
        A1, A2 = v_mul(ta, b1), v_mul(td, b2)
        rest = v_sub(p, v_add(v_mul(a, f_add(b0, b1)), v_mul(d, f_add(b2, b3))))
        c00, c01, c11 = f_add(c00, v_dot(A1, A1)), f_add(c01, v_dot(A1, A2)), f_add(c11, v_dot(A2, A2))
        x0, x1 = f_add(x0, v_dot(rest, A1)), f_add(x1, v_dot(rest, A2))
    det = f_sub(f_mul(c00, c11), f_mul(c01, c01))
    if det != 0.0:
        alpha = f_div(f_sub(f_mul(x0, c11), f_mul(c01, x1)), det)
        beta = f_div(f_sub(f_mul(c00, x1), f_mul(x0, c01)), det)
        if alpha > 0.0 and beta > 0.0:
            return alpha, beta
    return third_of(a, d), third_of(a, d)
```
