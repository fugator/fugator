---
type: rule
id: MODEL-23
title: "Vor dem ersten und nach dem letzten Schlüssel"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-23 Vor dem ersten und nach dem letzten Schlüssel

> Ort, Drehung und Größe eines Gelenks haben je ihre eigenen Schlüssel: Vor dem ersten gilt dieser, nach dem letzten der letzte, und was in der Bewegung keinen Schlüssel hat, bleibt wie in `rest`.

Satz N23 ([[ADR-0200]]). Ein Gelenk mit Schlüsseln für den Ort bei 0,5 s und 1,0 s, zu vier Zeiten; dann eines, dessen Drehung Schlüssel bei 0 s und 0,6 s hat und dessen Größe keinen, alle drei gefragt bei 0,75 s:

```pycon
>>> [asked_at([0.5, 1.0], t) for t in (0.25, 0.5, 0.75, 1.01)]
[0.5, 0.5, 0.75, 1.0]
>>> [asked_at(keys, 0.75) for keys in ([0.5, 1.0], [0.0, 0.6], [])]
[0.75, 0.6, None]
```

## Modell

```python
def asked_at(keys, t):
    """At which time the host reads the curve of the place, the rotation or the scale of a joint for the time t of the file; None: it
    has no keys, and what rest says stays."""
    return min(max(t, keys[0]), keys[-1]) if keys else None
```
