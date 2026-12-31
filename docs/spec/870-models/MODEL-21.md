---
type: rule
id: MODEL-21
title: "60 Haltungen in der Sekunde"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-21 60 Haltungen in der Sekunde

> `step` ist 1/60 s, und die n-te Haltung in `poses`, von 0 an, ist die n · `step` nach dem Anfang.

Satz N21 ([[ADR-0200]]).

```pycon
>>> [round(t, 4) for t in times_of([ [0.5, 0.55] ])]
[0.5, 0.5167, 0.5333, 0.55]
```

## Modell

```python
def times_of(tracks):
    """The time in the file of each pose of a motion."""
    begin, end = span_of(tracks)
    return [begin + n / 60 for n in range(number_of_poses(end - begin))]
```
