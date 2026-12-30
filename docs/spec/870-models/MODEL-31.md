---
type: rule
id: MODEL-31
title: "Vier Gelenke an einer Ecke"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-31 Vier Gelenke an einer Ecke

> `j0` bis `j3` sind die Plätze der vier Gelenke mit den größten Gewichten über 0 an der Ecke, das größte zuerst, bei Gleichstand der kleinere Platz, und `w0` bis `w3` ihre Gewichte, geteilt durch deren Summe; was übrig bleibt, ist 0.

Satz N31 ([[ADR-0200]]). Fünf Gelenke ziehen an einer Ecke, mit den Gewichten 0.4, 0.3, 0.1, 0.1 und 0.1. Vier bleiben, und die Summe 0.9 wird wieder 1:

```pycon
>>> places, weights = pulled({7: 0.4, 2: 0.3, 3: 0.1, 9: 0.1, 5: 0.1}, 0)
>>> places, [round(w, 4) for w in weights]
([7, 2, 3, 5], [0.4444, 0.3333, 0.1111, 0.1111])
>>> pulled({3: 0.5, 4: 0.0}, 9)
([3, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
```

## Modell

```python
def pulled(weights, own):
    """(j0 to j3, w0 to w3) of a corner; weights: place of a joint -> its weight in the file, own: the place of the node at which the part hangs."""
    most = sorted((k for k, w in weights.items() if w > 0.0), key=lambda k: (-weights[k], k))[:4]
    if not most:
        return [own, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]
    each, empty = [weights[k] for k in most], [0] * (4 - len(most))
    return most + empty, [single(w / sum(each)) for w in each] + [0.0] * len(empty)
```
