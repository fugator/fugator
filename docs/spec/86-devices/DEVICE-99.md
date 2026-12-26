---
type: rule
id: DEVICE-99
title: "Licht und Nachrichten, die nicht endlich sind"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-99 Licht und Nachrichten, die nicht endlich sind

> Ist ein Wert für Licht nicht endlich, bleibt der Kanal bei seinem letzten; eine Nachricht mit einer Zahl, die nicht endlich ist, wird nicht gesendet.

Satz N99 zu 6.5 Punkt 6 ([[ADR-0124]]). Ein Kanal bleibt bei seinem letzten Wert:

```pycon
>>> islands = run_until('(DmxOut licht :universe 1 :in [(wand Color :at 1)])\n(output licht.wand (rgb 1.0 0.5 0.2))', 1)
>>> islands.given['licht.wand'].append((1, Color((math.nan, 1.0, math.inf, 1.0))))
>>> channels(islands, 'licht', 1)[:3]
[255, 255, 51]
>>> [is_sent(m) for m in (OscMessage('/a', (1, 0.5, 'x', True)), OscMessage('/a', (0.5, math.nan)), 'an')]
[True, False, True]
>>> is_sent(Record('ControlChange', (('number', 7), ('value', math.inf)))), is_sent(Case('NoteOn', (60, math.nan))), is_sent(Case('NoteOff', (60,)))
(False, False, True)
```

## Modell

```python
def is_sent(message):
    """Does the host send this message: not one with a number that is not finite, nor one MIDI does not have (MIDI-01)."""
    parts = message.arguments if isinstance(message, OscMessage) else message.payload if isinstance(message, Case) else [
        v for f, v in message.fields] if isinstance(message, Record) else ()
    return all(math.isfinite(x) for x in parts if isinstance(x, float)) and not off_midi(message)
```
