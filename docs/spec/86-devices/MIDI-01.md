---
type: rule
id: MIDI-01
title: "Eine Nummer, die es bei MIDI nicht gibt"
status: proposed
decisions:
  - "[[ADR-0150]]"
---
# MIDI-01 Eine Nummer, die es bei MIDI nicht gibt

> Eine Note oder ein Regler, dessen Nummer unter 0 oder über 127 liegt, geht nicht an MIDI hinaus.

Satz N14 ([[ADR-0150]]), Karte zu [[NR-155]]. MIDI kennt die Nummern 0 bis 127. Wer zu einer Melodie eine Oktave addiert, kommt darüber; die Note fehlt dann, und ihr Loslassen auch. Die anderen gehen hinaus:

```pycon
>>> islands = run_until("""(MidiOut synth :device "K3")
... (every-when true (do
...   (send (NoteOn 60 1.0) -> synth)
...   (send (NoteOn (+ 120 12) 1.0) -> synth)
...   (send (NoteOff (+ 120 12)) -> synth)
...   (send (NoteOn -1 1.0) -> synth)
...   (send (NoteOn 127 1.0) -> synth)))""", 1)
>>> [to_midi(m) for m in received(islands, 'synth')]
[('note-on', 60, 127), ('note-on', 127, 127)]
```

Ein Regler ebenso:

```pycon
>>> [is_sent(Record('ControlChange', (('number', n), ('value', 0.5)))) for n in (-1, 0, 127, 128)]
[False, True, True, False]
```

## Modell

```python
def numbers_of(message):
    """What a message to MIDI carries: its number, and with a NoteOn or a ControlChange its strength."""
    return message.payload if isinstance(message, Case) else [v for f, v in message.fields]


def off_midi(message):
    """Is this a note or a controller whose number MIDI does not have?"""
    return getattr(message, 'name', None) in ('NoteOn', 'NoteOff', 'ControlChange') and not 0 <= numbers_of(message)[0] <= 127
```
