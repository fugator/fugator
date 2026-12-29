---
type: rule
id: MODEL-19
title: "Eine Größe je Achse, unter der etwas hängt"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-19 Eine Größe je Achse, unter der etwas hängt

> Sonst ist `scale` die dritte Wurzel aus dem Betrag des Produkts der drei Größen.

Satz N19 ([[ADR-0200]]). Eine `Pose` hat eine Größe für alle Achsen ([[POSE-05]]), und was darunter hängt und sich dreht, würde sonst schief. Der Host meldet den Knoten. An (2, 1, 4) ist es 2:

```pycon
>>> scaled((2.0, 1.0, 4.0), True, False), scaled((2.0, 1.0, -4.0), False, True), scaled((0.0, 1.0, 4.0), True, False)
(((1.0, 1.0, 1.0), 2.0), ((1.0, 1.0, 1.0), 2.0), ((1.0, 1.0, 1.0), 0.0))
```

## Modell

```python
def in_the_middle(scales):
    return single(abs(scales[0] * scales[1] * scales[2]) ** (1 / 3))
```
