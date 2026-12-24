---
type: rule
id: LINE-11
title: "Vor dem ersten und nach dem letzten Key"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-11 Vor dem ersten und nach dem letzten Key

> Vor dem ersten `Key` gilt sein Wert, nach dem letzten der des letzten.

T6 des Pakets ([[ADR-0145]], P12), wie bei einer Animation ([[ANIM-12]]).

```fuga clean value=[0.25|0.25|0.5|1.0|1.0]
(Timeline stueck (Track wind (Key 0:10 0.25) (Key 0:12 0.75) (Key 0:20 1.0)))
(let [w (fn [s] (track stueck.wind (seconds s)))] [(w -1.0) (w 5.0) (w 11.0) (w 20.0) (w 600.0)])
```

## Modell

```python
def track_value(keys, k, node, run):
    """The value of a track of Keys at k (LINE-11, LINE-12)."""
    begun = [n for n, key in enumerate(keys) if at(key) <= k]
    if not begun or begun[-1] + 1 == len(keys):
        return key_value(keys[begun[-1] if begun else 0], node, run)
    return between(keys[begun[-1]], keys[begun[-1] + 1], k, node, run)
```
