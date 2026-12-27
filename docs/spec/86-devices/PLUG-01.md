---
type: rule
id: PLUG-01
title: "Ein Teil des Namens genügt"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`names_meant` sagt es; welche Geräte ein Rechner hat, weiß der Host"
---
# PLUG-01 Ein Teil des Namens genügt

> Ein Text hinter `:device` meint die Geräte, deren Name genau so lautet, und wo keines so heißt, die, in deren Namen er vorkommt.

Antwort A der Karte 1, „Ja, ein Teil genügt“ ([[ADR-0176]], zu #912). `:device "Keystation"` findet das Instrument, das sich als `Keystation 49 MK3` meldet, auch unter Linux, wo Nummern dahinter stehen, die nach jedem Einstecken andere sind:

```pycon
>>> names_meant('Keystation', ['Keystation 49 MK3', 'Arturia KeyStep 32'])
['Keystation 49 MK3']
>>> names_meant('Keystation', ['Midi Through 14:0', 'Keystation 49 MK3:Keystation 49 MK3 MIDI 1 24:0'])
['Keystation 49 MK3:Keystation 49 MK3 MIDI 1 24:0']
```

Heißt eines genau so, meint der Text nur dieses:

```pycon
>>> names_meant('K3', ['K3 Mini', 'K3'])
['K3']
```

Groß und klein geschrieben ist nicht dasselbe:

```pycon
>>> names_meant('keystation', ['Keystation 49 MK3'])
[]
```

Der Satz gilt für jede Art. Bei einem `Serial` ist der Name der des Anschlusses: `"usbmodem"` findet auf einem Mac das Arduino an `/dev/cu.usbmodem14201`, gleich in welcher Buchse es steckt. `"COM1"` meint unter Windows `COM1`, und nur wo es den nicht gibt, auch `COM10`:

```pycon
>>> names_meant('usbmodem', ['/dev/cu.Bluetooth-Incoming-Port', '/dev/cu.usbmodem14201'])
['/dev/cu.usbmodem14201']
>>> names_meant('COM1', ['COM1', 'COM10']), names_meant('COM1', ['COM10'])
(['COM1'], ['COM10'])
```

Ob zwei verschiedene Texte dasselbe Gerät meinen, sieht der Prüfer nicht; [[DEVICE-59]] vergleicht die Angaben, wie sie dastehen:

```fuga clean value=true
(MidiOut synth :device "K3")
(MidiOut bass :device "K3 Mini")
(ok? synth)
```

## Modell

```python
def names_meant(text, names):
    """The names a text behind :device means, of those by which the system calls the devices of this kind."""
    return [name for name in names if name == text] or [name for name in names if text in name]
```
