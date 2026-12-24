---
type: rule
id: DEVICE-64
title: "Klang hält nicht"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-64 Klang hält nicht

> Gibt niemand mehr etwas an ein Gerät der Art `AudioOut` aus, blendet es in höchstens einem Block aus und ist dann still.

Satz N64 zu F5, 6.3 ([[ADR-0124]]). „Klang hält nie“ (NE 6.3): Ein stehender Ton wäre ein Pfeifen oder ein Knacken. Die Sitzung zeigt, was die Boxen zu einer Zeit bekommen; danach ist es still:

```pycon
>>> islands = run_until('''(AudioOut boxen)
... (defisland gong :tick 48000 :block 256
...   (let [n (+ (prev n 0) 1)] (when (< n 3) (output boxen 0.5))))
... 1''', 1)
>>> [sounds(islands, 'boxen', tick_time(48000, k)) for k in (0, 1, 2, 3)]
[0.5, 0.5, 0.0, 0.0]
```

## Modell

```python
def sounds(islands, target, time):
    """The sample an output for sound gets at this time; 0.0 where none is given. How the host fades out within a block the
    model does not compute."""
    return next((value for when, value in reversed(islands.given.get(target, [])) if when == time), 0.0)
```
