---
type: rule
id: DEVICE-92
title: "Was MidiOut nimmt"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`for_a_device` in [[DEVICE-90]]"
---
# DEVICE-92 Was MidiOut nimmt

> Ein Gerät der Art `MidiOut` nimmt `NoteEvent` und `ControlChange`.

Satz N92 zu P7 ([[ADR-0124]]). Ohne `:channel` geht es auf Kanal 1 hinaus.

```fuga clean value=()
(MidiOut synth :device "K3")
(do (send (NoteOn 60 0.5) -> synth) (send (ControlChange :number 7 :value 1.0) -> synth))
```
```fuga finding=E-TYP-09@2
(MidiOut synth :device "K3")
(send 60 -> synth)
```

Beide Wege in die eine Richtung: mit `send` und über `:to`, auch von mehreren Islands ([[PORT-10]]):

```fuga clean
(MidiOut synth :device "K3")
(defisland a :tick 60 :out [(n (Events NoteEvent) :to synth)] (send (NoteOn 60 0.5) -> n))
(defisland b :tick 60 (send (NoteOff 60) -> synth))
```
