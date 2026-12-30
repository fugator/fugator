---
type: rule
id: PLUG-18
title: "Ein Kanal bei MIDI"
status: decided
decisions:
  - "[[ADR-0183]]"
  - "[[ADR-0202]]"
diagnostic: E-GERAET-02
---
# PLUG-18 Ein Kanal bei MIDI

> Steht hinter `:channel` keine ganze Zahl von 1 bis 16, meldet der Prüfer `E-GERAET-02`.

Zu #971, Punkt 1 ([[ADR-0183]]), für `MidiIn` und `MidiOut`, wie [[PLUG-03]] für einen Port. Einen anderen Kanal hat MIDI nicht. Manche Geräte und Programme zählen ihre Kanäle ab 0; wer die 0 von dort übernimmt, hörte ohne den Fehler nichts oder spielte auf einem fremden Kanal. Der Kanal eines `Timecode` ist einer der Tonkarte, und für ihn gilt [[TC-12]].

```fuga finding=E-GERAET-02@1
(MidiOut synth :device "K3" :channel 0)
(send (NoteOn 60 0.5) -> synth)
```

```fuga clean value=()
(MidiOut synth :device "K3" :channel 16)
(send (NoteOn 60 0.5) -> synth)
```

```fuga finding=E-GERAET-02@1
(MidiIn tasten :channel 17)
(count (port tasten notes))
```

Ohne `:channel` hört ein `MidiIn` alle Kanäle ([[DEVICE-26]]), und ein `MidiOut` spielt auf Kanal 1 ([[DEVICE-92]]):

```pycon
>>> [[f.code for f in channel_not_there(gather(read(f'(MidiIn tasten{c})')))] for c in ('', ' :channel 1', ' :channel 16', ' :channel 0', ' :channel 17', ' :channel -1', ' :channel 1.0', ' :channel "1"', ' :channel _')]
[[], [], [], ['E-GERAET-02'], ['E-GERAET-02'], ['E-GERAET-02'], ['E-GERAET-02'], ['E-GERAET-02'], []]
```

## Modell

```python
@rule('PLUG-18')
def channel_not_there(facts):
    return number_off([d for d in facts.notes.get('devices', []) if d.items[0].text in ('MidiIn', 'MidiOut')], ':channel', 16)
```
