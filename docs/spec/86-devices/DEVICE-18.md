---
type: rule
id: DEVICE-18
title: "Was level misst"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-18 Was level misst

> Ein Gerät der Art `AudioIn` hat einen Ausgang `level` vom Typ `Float`: die Wurzel aus dem Mittel der Quadrate der Samples seit dem vorigen Wert, am lautesten Kanal.

Satz N18 zu F3 ([[ADR-0124]]). Deine Antwort „Den mittleren Pegel“ auf Karte 3. Ein voll ausgesteuerter Ton gibt etwa 0.71:

```pycon
>>> level([(1.0,), (-1.0,), (0.0,), (0.0,)])
0.7071067690849304
>>> level([(0.5, 0.0), (-0.5, 0.25)])
0.5
```

## Modell

```python
def level(samples):
    """The level of samples, each with one number per channel, at the loudest channel."""
    return max(single(math.sqrt(sum(x * x for x in channel) / len(channel))) for channel in zip(*samples))
```
