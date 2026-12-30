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

Eine Quelle aus einer Datei erkennt der Host an nichts wieder ([[87-files]]); zwei dürfen dieselbe Datei lesen:

```fuga clean value=false,false
(Video film :file "wal.mp4")
(Video spiegel :file "wal.mp4" :loop true)
(or (ok? film) (ok? spiegel))
```

## Modell

```python
def options_of(tree):
    """The options of a device by their word; one left out and what stands for it are the same."""
    written = {key.text: text_of(value) for key, value in read_parts(tree, 1)[1]}
    return {':device': ':default', ':name': f'"{given_name(tree)}"', **DEVICES[tree.items[0].text].left_out, **written}


def identity(tree):
    """What the host tells two devices of one kind apart by."""
    kind, options = tree.items[0].text, options_of(tree)
    return (kind, *(options.get(word) for word in DEVICES[kind].known_by))


@rule('DEVICE-59')
def one_device_twice(facts):
    ready = [d for d in facts.notes.get('devices', []) if set_up(d) and DEVICES[d.items[0].text].known_by]
    for d in ready:
        others = [given_name(o) for o in ready if o is not d and identity(o) == identity(d)]
        if others:
            yield Finding('E-GERAET-04', d.line, f'{given_name(d)} und {others[0]} öffnen dasselbe Gerät')
```
