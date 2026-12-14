---
type: rule
id: RASTER-57
title: "Zustand pro Pixel ist prev auf dem ganzen Raster"
status: decided
source: "E9 Regel 11"
decisions:
  - "[[ADR-0058]]"
---
# RASTER-57 Zustand pro Pixel ist prev auf dem ganzen Raster

> Zustand pro Pixel ist `prev` auf dem ganzen Raster; bei Größenänderung wird umgerechnet.

Der Satz aus E9 Regel 11, wörtlich ([[ADR-0058]], Z1.32). Im ersten Tick `[1.0 2.0 | 3.0 4.0]`, im zweiten `[2.0 4.0 | 6.0 8.0]`:

```fuga clean value=2x2[1.0;2.0|3.0;4.0],2x2[2.0;4.0|6.0;8.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) a)]
  s)
```

Die Umrechnung bei einer anderen Größe sagt [[RASTER-58]], und wann sich die Größe in einer Zelle ändert, fragt [[NR-84]]. Ein Raster aus der Zelle merkt sich, dass es aus einer Zelle kommt; der Startwert nicht. Hat der Startwert eine andere Größe, scheitert der Ausdruck wie jeder mit zwei Größen ([[RASTER-24]]):

```fuga clean open=failure size=2x2
(let [a (generate (rel 1.0) (fn [p] 1.0))
      k 0.5
      s (+ (prev s (generate (rel k) (fn [p] 0.0))) a)]
  s)
```

## Modell

```python
def from_cell(original):
    """prev: a raster that comes from a cell carries that with it (RASTER-58)."""
    def evaluate_prev(node, env, run):
        value = original(node, env, run)
        if isinstance(value, Raster) and cell_of(node, env) in run.cells:
            return replace(value, held=True)
        return value
    return evaluate_prev


FORMS['prev'] = from_cell(FORMS['prev'])
```
