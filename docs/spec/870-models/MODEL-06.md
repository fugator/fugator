---
type: rule
id: MODEL-06
title: "Eine Zahl, die nicht endlich ist"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-06 Eine Zahl, die nicht endlich ist

> Eine Modelldatei mit einer Zahl, die nicht endlich ist, lässt sich nicht lesen.

Satz N6 ([[ADR-0200]]). Eine einzige solche Ecke risse sonst in jedem Tick ein Loch in die Figur, und niemand sähe, woher. `readable` bekommt die Zahlen einer Datei:

```pycon
>>> readable([0.0, -1.5, 3e38]), readable([0.0, math.nan]), readable([math.inf]), readable([])
(True, False, False, True)
```

## Modell

```python
def readable(numbers):
    """Does the host read a model file in which these numbers stand?"""
    return all(math.isfinite(x) for x in numbers)
```
