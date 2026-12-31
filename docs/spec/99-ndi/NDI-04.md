---
type: rule
id: NDI-04
title: "NdiIn ohne :device"
status: decided
decisions:
  - "[[ADR-0204]]"
---
# NDI-04 NdiIn ohne :device

> Ein `NdiIn` ohne `:device` meint die erste Quelle von NDI.

Satz N4 zu P2 ([[ADR-0204]]). Ein Standardgerät wie bei einer Kamera hat das Netzwerk nicht. In welcher Folge die Quellen zählen, sagt [[NDI-06]]. NDI nennt jede mit dem Namen ihres Rechners und ihrem eigenen:

```pycon
>>> netz = ['REGIE (Kamera 10)', 'REGIE (Kamera 2)', 'ATEM (Programm)']
>>> source_meant(read('(NdiIn a)')[0], netz), source_meant(read('(NdiIn a :device :default)')[0], netz)
(['ATEM (Programm)'], ['ATEM (Programm)'])
```

Mit `:device` ist es die mit diesem Namen oder einem Teil davon ([[PLUG-01]], [[PLUG-02]]) oder die mit dieser Nummer ([[PLUG-04]]). Meint die Angabe keine, ist das Gerät nicht da ([[DEVICE-52]]):

```pycon
>>> netz = ['REGIE (Kamera 10)', 'REGIE (Kamera 2)', 'ATEM (Programm)']
>>> [source_meant(read(f'(NdiIn a :device {d})')[0], netz) for d in ('"Kamera"', '"REGIE (Kamera 10)"', '0', '1', '2')]
[['REGIE (Kamera 2)'], ['REGIE (Kamera 10)'], ['ATEM (Programm)'], ['REGIE (Kamera 2)'], ['REGIE (Kamera 10)']]
>>> [source_meant(read(f'(NdiIn a :device {d})')[0], netz) for d in ('"Titel"', '3', '-1', '0.5')], source_meant(read('(NdiIn a)')[0], [])
([[], [], [], []], [])
```

Zwei ohne `:device` sind dasselbe Gerät ([[DEVICE-59]]); wer das Bild zweimal braucht, liest es zweimal:

```fuga finding=E-GERAET-04@1,E-GERAET-04@2
(NdiIn a)
(NdiIn b :size [640 360])
(ok? a)
```

## Modell

```python
def source_meant(tree, names, own=()):
    """The source of NDI an NdiIn takes, of those the network names, without the ones the program sends itself: one or none."""
    there, device = in_turn(names, own), option(read_parts(tree, 1)[1], ':device')
    if device is None or text_of(device) == ':default':
        return there[:1]
    if is_number(device):
        return [name for i, name in enumerate(there) if i == number_of(device)]
    return names_meant(string_of(device.text), there)[:1]
```
