---
type: rule
id: MODEL-42
title: "Eine Normale ohne Länge"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-42 Eine Normale ohne Länge

> Hat das Dreieck keine Fläche oder eine Normale in der Datei keine Länge, ist `normal` (0, 0, 1).

Satz N42 ([[ADR-0200]]). Ein Dreieck mit zweimal derselben Ecke, und eine Normale, die in der Datei aus drei Nullen besteht. Eine mit einer Länge bekommt die Länge 1 ([[MODEL-38]]):

```pycon
>>> face_normal((0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 2.0, 0.0)), of_length_one((0.0, 0.0, 0.0)), of_length_one((0.0, 3.0, 0.0))
((0.0, 0.0, 1.0), (0.0, 0.0, 1.0), (0.0, 1.0, 0.0))
```

## Modell

```python
def of_length_one(v):
    n = math.sqrt(sum(k * k for k in v))
    return tuple(k / n for k in v) if n else (0.0, 0.0, 1.0)
```
