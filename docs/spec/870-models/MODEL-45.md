---
type: rule
id: MODEL-45
title: "Wie herum die Ecken laufen"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-45 Wie herum die Ecken laufen

> Von der Vorderseite eines Dreiecks gesehen laufen seine Ecken in `mesh` gegen die Uhr, auch in einem Spiegelbild.

Satz N45 ([[ADR-0200]]). So zeigt die Normale nach [[MODEL-38]] aus der Figur heraus. Ein Teil, den die Datei an einer Achse spiegelt ([[MODEL-18]]), liefe sonst andersherum; an zwei Achsen gespiegelt ist er nur gedreht:

```pycon
>>> run_round(['a', 'b', 'c'], (-1.0, 1.0, 1.0)), run_round(['a', 'b', 'c'], (-1.0, -1.0, 1.0)), run_round(['a', 'b', 'c'], (-2.0, -1.0, -1.0))
(['a', 'c', 'b'], ['a', 'b', 'c'], ['a', 'c', 'b'])
```

## Modell

```python
def run_round(corners, scales):
    """The corners of a triangle in the order of the mesh; scales: those that stand in its corners (MODEL-18)."""
    a, b, c = corners
    return [a, c, b] if scales[0] * scales[1] * scales[2] < 0.0 else [a, b, c]
```
