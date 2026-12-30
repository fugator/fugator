---
type: rule
id: MODEL-41
title: "Eine Bewegung ohne Schlüssel"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-41 Eine Bewegung ohne Schlüssel

> Eine Bewegung ohne Schlüssel steht nicht in `motions`.

Satz N41 ([[ADR-0200]]). Sie hätte weder Anfang noch Ende ([[MODEL-20]]). Programme schreiben solche leeren Bewegungen gern mit, und `(at m.motions 0)` träfe sonst oft eine, die nichts tut. Drei Bewegungen, jede mit den Zeiten der Schlüssel ihrer Gelenke:

```pycon
>>> with_keys([('winken', [[0.0, 1.0]]), ('leer', [[], []]), ('gehen', [[], [0.5]])])
['winken', 'gehen']
```

## Modell

```python
def with_keys(motions):
    """The names of the motions that arrive; motions: (name, tracks), tracks as in span_of."""
    return [name for name, tracks in motions if any(tracks)]
```
