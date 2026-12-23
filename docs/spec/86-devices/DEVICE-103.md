---
type: rule
id: DEVICE-103
title: "Eine Lautstärke gleitet"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# DEVICE-103 Eine Lautstärke gleitet

> Ein Faktor an einem `Audio` geht vom Wert des vorigen Ticks zu dem dieses Ticks in einer geraden Linie über.

Satz N23 zu P8 ([[ADR-0133]]). Zu P8. Wer die Lautstärke in jedem Tick neu rechnet, hört keine Stufen. Von 1.0 auf 0.0 in einem Tick ist sie nach der Hälfte seiner Samples 0.5:

```pycon
>>> [gliding(1.0, 0.0, k, 800) for k in (0, 200, 400, 799)]
[1.0, 0.75, 0.5, 0.0012499999720603228]
>>> gliding(0.5, 0.5, 13, 800)
0.5
```

## Modell

```python
def gliding(before, now_, k, samples):
    """The factor at the k-th of the samples that lie in a tick, between the factor of the tick before and that of this one."""
    return single(before + (now_ - before) * k / samples)
```
