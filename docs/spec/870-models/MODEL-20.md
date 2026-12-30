---
type: rule
id: MODEL-20
title: "Anfang und Ende einer Bewegung"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-20 Anfang und Ende einer Bewegung

> Eine Bewegung beginnt mit ihrem ersten Schlüssel in der Datei und endet mit ihrem letzten.

Satz N20 ([[ADR-0200]]). Blender beginnt bei Bild 1 und nicht bei 0; ohne den Satz begänne jede Schleife mit einem Ruck. Schlüssel zweier Gelenke in Sekunden:

```pycon
>>> span_of([[0.5, 1.0], [0.25, 0.75]]), span_of([[2.0]])
((0.25, 1.0), (2.0, 2.0))
```

## Modell

```python
def span_of(tracks):
    """(beginning, end) of a motion; tracks: the times of the keys, a list for each joint it moves."""
    times = [t for keys in tracks for t in keys]
    return min(times), max(times)
```
