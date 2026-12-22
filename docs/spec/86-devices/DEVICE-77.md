---
type: rule
id: DEVICE-77
title: "Ein Kanal klingt überall gleich"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-77 Ein Kanal klingt überall gleich

> `Float` klingt an einem Gerät der Art `AudioOut` auf allen Kanälen gleich.

Satz N77 zu P4 ([[ADR-0124]]). Ein `Float` schreibt die Sitzung als Zahl, ein `Stereo` als zwei:

```pycon
>>> played(0.5, 2), played(0.5, 1), played((0.5, 0.25), 2)
([0.5, 0.5], [0.5], [0.5, 0.25])
```

## Modell

```python
def played(sample, channels_):
    """What each channel of an AudioOut plays for a sample: a Float, or a Stereo as (left, right)."""
    left, right = sample if isinstance(sample, tuple) else (sample, sample)
    out = [left, right] if channels_ == 2 else [single((left + right) / 2) if math.isfinite(left + right) else math.nan]
    return [min(1.0, max(-1.0, x)) if math.isfinite(x) else 0.0 for x in out]
```
