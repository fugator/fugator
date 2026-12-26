---
type: rule
id: DRAW-74
title: "Gleiche Lage zählt nicht"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-74 Gleiche Lage zählt nicht

> Ein Eckpunkt mit derselben Lage wie sein Vorgänger zählt für `fit-curve` nicht.

Satz N60 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]]). Ein Stift, der still steht, schickt dieselbe Lage mehrmals; zwischen zwei gleichen Lagen gäbe es keine Richtung und keinen Weg ([[DRAW-76]]). Felder außer `pos` zählen dafür nicht:

```pycon
>>> fit = lambda xs: show_value(run_ticks(read(f'(fit-curve [{xs}] :tolerance 0.1)'), 1, ())[0][0])
>>> fit('(vec2 0.0 0.0) (vec2 0.0 0.0) (vec2 1.0 0.0)') == fit('(vec2 0.0 0.0) (vec2 1.0 0.0)')
True
```

## Modell

```python
def distinct(xs):
    xs = [v for v in xs if all_finite([place(v)])]        # FINITE-24
    return [v for k, v in enumerate(xs) if k == 0 or place(v) != place(xs[k - 1])]


def place(vertex):
    """The components of the place of a vertex: of itself or of its pos, in its own dimensions."""
    return (dict(vertex.fields)['pos'] if isinstance(vertex, Record) else vertex).components
```
