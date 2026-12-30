---
type: rule
id: MODEL-06
title: "Eine Zahl, die nicht endlich ist"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-06 Eine Zahl, die nicht endlich ist

> Eine Modelldatei, aus der eine Zahl in die Figur käme, die als `Float` nicht endlich ist, lässt sich nicht lesen.

Satz N6 ([[ADR-0200]]). Eine einzige solche Ecke risse sonst in jedem Tick ein Loch in die Figur, und niemand sähe, woher. `readable` bekommt die Zahlen einer Datei; 1e39 ist in FBX endlich und als `Float` nicht:

```pycon
>>> readable([0.0, -1.5, 3e38]), readable([0.0, math.nan]), readable([math.inf]), readable([1e39]), readable([])
(True, False, False, False, True)
```

## Modell

```python
def readable(numbers):
    """Does the host read a model file from which these numbers would come?"""
    return all(math.isfinite(single(x)) for x in numbers)
```
