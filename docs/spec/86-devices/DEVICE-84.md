---
type: rule
id: DEVICE-84
title: "Eine Liste, die nicht passt"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-84 Eine Liste, die nicht passt

> Ist die Liste kürzer als n, sind die übrigen Lampen aus; ist sie länger, fallen die letzten Elemente weg.

Satz N84 zu P13 ([[ADR-0124]]).

```pycon
>>> lampen = '(DmxOut licht :universe 1 :in [(reihe Float :at 1 :count 3) (dahinter Float :at 4)])\n'
>>> channels(run_until(lampen + '(output licht.reihe (list 1.0 1.0))', 1), 'licht', 0)[:4]
[255, 255, 0, 0]
>>> channels(run_until(lampen + '(output licht.reihe (list 1.0 1.0 1.0 1.0))', 1), 'licht', 0)[:4]
[255, 255, 255, 0]
```

Aus ist eine Lampe auch, wenn sie vorher an war:

```pycon
>>> islands = run_until(lampen_an := '''(DmxOut licht :universe 1 :in [(reihe Float :at 1 :count 2)])
... (let [n (+ (prev n 0) 1)] (output licht.reihe (if (= n 1) (list 1.0 1.0) (list 1.0))))''', 2)
>>> [channels(islands, 'licht', SHOW.time(k))[:2] for k in (0, 2)]
[[255, 255], [255, 0]]
```

## Modell

```python
def channels(islands, device, time):
    """Where the channels 1 to 512 of a DmxOut stand at this time: what was given last, or what a chain says (FALLBACK-04)."""
    out = [0] * 512
    for target, sink in islands.heads.sinks.items():
        if sink.node is islands.heads.devices.get(device):
            for value in (v for when, v in islands.given.get(target, []) if when <= time):
                lamps_ = list(value) if isinstance(value, Items) else [value]
                levels = [x for lamp in lamps_ for x in levels_of(lamp)]
                numbers = channels_of(sink.entry)
                for c, x in zip(numbers, levels + [0] * len(numbers)):
                    out[c - 1] = out[c - 1] if x is None else x      # one that is not finite changes nothing (DEVICE-99)
            last = max((when for when, v in islands.given.get(target, []) if when <= time), default=0)
            fallen = fallen_back(islands, sink, (time - last) / SECOND)
            if fallen is not None:                                   # each lamp of the entry gets the same (FALLBACK-11)
                for k, c in enumerate(channels_of(sink.entry)):
                    x = fallen[k % len(fallen)]
                    out[c - 1] = out[c - 1] if x is None else x      # as above (DEVICE-99)
    return out
```
