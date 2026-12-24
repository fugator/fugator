---
type: rule
id: DEVICE-93
title: "Von 1.0 auf 127"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-93 Von 1.0 auf 127

> Eine Stärke oder ein Reglerwert x geht an MIDI als `(round-int (* 127.0 x))`, mit `x` auf 0.0 bis 1.0 begrenzt, und die Stärke eines `NoteOn` als mindestens 1.

Satz N93 zu P7 ([[ADR-0124]]). Eine Note mit der Stärke 0 wäre ein Loslassen ([[DEVICE-24]]); eine sehr leise wird darum nie zur 0.

```pycon
>>> [to_midi(m) for m in (Case('NoteOn', (60, 1.0)), Case('NoteOn', (60, 0.0)), Case('NoteOff', (60,)), Case('NoteOff', (0,)))]
[('note-on', 60, 127), ('note-on', 60, 1), ('note-off', 60, 0), ('note-off', 0, 0)]
>>> [to_midi(Record('ControlChange', (('number', 7), ('value', x)))) for x in (0.0, 0.5, 2.0)]
[('control', 7, 0), ('control', 7, 64), ('control', 7, 127)]
>>> to_midi(Case('NoteOn', (128, 1.0)))
Traceback (most recent call last):
    ...
Unspecified: NR-155: die Nummer 128 an MIDI
```

## Modell

```python
def to_midi(message):
    """The message of MIDI for a NoteEvent or a ControlChange: its kind and two numbers from 0 to 127."""
    kind = {'NoteOn': 'note-on', 'NoteOff': 'note-off', 'ControlChange': 'control'}[message.name]
    number, *rest = message.payload if isinstance(message, Case) else [v for f, v in message.fields]
    if not 0 <= number <= 127:
        open_question('NR-155', f'die Nummer {number} an MIDI')
    strength = nearest_int(single(127.0 * min(1.0, max(0.0, rest[0])))) if rest else 0
    return kind, number, max(1, strength) if kind == 'note-on' else strength
```
