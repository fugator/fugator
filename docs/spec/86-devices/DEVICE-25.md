---
type: rule
id: DEVICE-25
title: "Von 127 auf 1.0"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`from_midi` in [[DEVICE-24]]"
---
# DEVICE-25 Von 127 auf 1.0

> Stärken und Reglerwerte von MIDI liefert das Gerät geteilt durch 127.

Satz N25 zu P7 ([[ADR-0124]]). Der Regler ganz oben ist 1.0.

```pycon
>>> [str(from_midi(*m)[1]) for m in (('control', 7, 127), ('control', 7, 0), ('note-on', 60, 64))]
['(ControlChange :number 7 :value 1.0)', '(ControlChange :number 7 :value 0.0)', '(NoteOn 60 0.5039370059967041)']
```
