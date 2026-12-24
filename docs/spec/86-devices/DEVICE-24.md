---
type: rule
id: DEVICE-24
title: "Eine Note mit der Stärke 0"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-24 Eine Note mit der Stärke 0

> Eine Note mit der Stärke 0 liefert ein Gerät der Art `MidiIn` als `NoteOff`.

Satz N24 zu P7 ([[ADR-0124]]). So meint es der MIDI-Standard.

```pycon
>>> [str(v) for v in from_midi('note-on', 60, 0) + from_midi('note-on', 60, 127) + from_midi('note-off', 60, 64)]
['notes', '(NoteOff 60)', 'notes', '(NoteOn 60 1.0)', 'notes', '(NoteOff 60)']
```

## Modell

```python
def from_midi(kind, number, value):
    """(output, value) for a message of MIDI: note-on, note-off or control with its two numbers from 0 to 127."""
    if kind == 'control':
        return 'controls', Record('ControlChange', (('number', number), ('value', single(value / 127))))
    if kind == 'note-off' or value == 0:
        return 'notes', Case('NoteOff', (number,))
    return 'notes', Case('NoteOn', (number, single(value / 127)))
```
