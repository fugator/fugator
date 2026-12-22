---
type: rule
id: DEVICE-59
title: "Zwei Deklarationen für ein Gerät"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-GERAET-04
---
# DEVICE-59 Zwei Deklarationen für ein Gerät

> Stimmen zwei eingerichtete Geräte einer Art in allen Angaben überein, an denen der Host sie erkennt, meldet der Prüfer `E-GERAET-04` an beiden.

Satz N59 zu P14 ([[ADR-0124]]). Woran der Host ein Gerät erkennt, sagt die Tabelle in [[86-devices]]; ohne `:device` ist es das Standardgerät.

```fuga finding=E-GERAET-04@1,E-GERAET-04@2
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(OscIn tuer :port 9000 :out [(offen Bool :init false)])
(port sensor abstand)
```
```fuga finding=E-GERAET-04@1,E-GERAET-04@2
(AudioIn mic)
(AudioIn raum :device :default :channels 2)
(port mic level)
```
```fuga finding=E-GERAET-04@1,E-GERAET-04@2
(MidiOut synth :device "K3")
(MidiOut bass :device "K3" :channel 1)
(ok? synth)
```

Eine andere Art, ein anderer Kanal und ein Gerät, das nicht eingerichtet ist, sind nicht dasselbe:

```fuga clean value=true
(MidiIn tasten :device "K3")
(MidiOut synth :device "K3")
(MidiOut bass :device "K3" :channel 2)
(ok? synth)
```
```fuga finding=W-HINWEIS-23@1,W-HINWEIS-23@2 value=false
(Gpio a)
(Gpio b)
(ok? a)
```

## Modell

```python
def identity(tree):
    """What the host tells two devices of one kind apart by; none written and what stands for it are the same."""
    kind, pairs = DEVICES[tree.items[0].text], read_parts(tree, 1)[1]
    left_out = {':device': ':default', **kind.left_out}
    return (tree.items[0].text, *(left_out.get(word) if option(pairs, word) is None else text_of(option(pairs, word)) for word in kind.known_by))


@rule('DEVICE-59')
def one_device_twice(facts):
    ready = [d for d in facts.notes.get('devices', []) if set_up(d)]
    for d in ready:
        others = [o.items[1].text for o in ready if o is not d and identity(o) == identity(d)]
        if others:
            yield Finding('E-GERAET-04', d.line, f'{d.items[1].text} und {others[0]} öffnen dasselbe Gerät')
```
