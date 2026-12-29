---
type: rule
id: MODEL-23
title: "Vor dem ersten und nach dem letzten Schlüssel"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-23 Vor dem ersten und nach dem letzten Schlüssel

> Vor seinem ersten Schlüssel gilt an einem Gelenk dieser, nach seinem letzten der letzte.

Satz N23 ([[ADR-0200]]). Ein Gelenk mit Schlüsseln bei 0,5 s und 1,0 s, zu vier Zeiten:

```pycon
>>> [asked_at([0.5, 1.0], t) for t in (0.25, 0.5, 0.75, 1.01)]
[0.5, 0.5, 0.75, 1.0]
```

## Modell

```python
def asked_at(keys, t):
    """At which time the host reads the curve of a joint for the time t of the file."""
    return min(max(t, keys[0]), keys[-1])
```
