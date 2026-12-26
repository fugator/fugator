---
type: rule
id: PLUG-02
title: "Wenn mehrere Geräte passen"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`devices_meant` sagt es; welche Geräte ein Rechner hat, weiß der Host"
---
# PLUG-02 Wenn mehrere Geräte passen

> Meint `:device` mehrere Geräte, steht ein `MidiIn` für alle und jede andere Deklaration für das erste, das sich öffnen lässt.

Antwort A der Karte 1 ([[ADR-0176]], zu #912, Punkt 1 und 2). Zwei gleiche Keyboards hören also beide auf `tasten`, wie ohne `:device` alle ([[DEVICE-26]]); ein `MidiOut`, eine Kamera und ein Anschluss sind immer eines, in der Reihenfolge, in der das System sie nennt:

```pycon
>>> namen = ['Keystation 49 MK3', 'Arturia KeyStep 32', 'Keystation 88']
>>> devices_meant('MidiIn', 'Keystation', namen)
['Keystation 49 MK3', 'Keystation 88']
>>> devices_meant('MidiOut', 'Keystation', namen)
['Keystation 49 MK3']
>>> devices_meant('MidiIn', 'Minilab', namen), devices_meant('MidiOut', 'Minilab', namen)
([], [])
```

Ein `MidiIn` ist da, solange eines davon da ist. Jede andere Deklaration bleibt bei dem Gerät, das sie geöffnet hat, bis es verschwindet, auch wenn jemand inzwischen eines einsteckt, das besser passt. Meint der Text keines, ist das Gerät nicht da ([[DEVICE-52]]). Alles das gilt auch, wo mehrere denselben Namen haben:

```pycon
>>> devices_meant('MidiIn', 'K3', ['K3', 'K3', 'K3 Mini']), devices_meant('Camera', 'C920', ['C920', 'C920'])
(['K3', 'K3'], ['C920'])
```

## Modell

```python
def devices_meant(kind, text, names):
    """The devices a declaration of this kind with this :device is, of those the system names and can open, in its order."""
    found = names_meant(text, names)
    return found if kind == 'MidiIn' else found[:1]
```
