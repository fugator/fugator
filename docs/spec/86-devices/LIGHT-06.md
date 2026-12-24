---
type: rule
id: LIGHT-06
title: "Art-Net ohne Adresse"
status: proposed
decisions:
  - "[[ADR-0152]]"
---
# LIGHT-06 Art-Net ohne Adresse

> Ohne `:address` geht Art-Net nur an die Geräte, die im Netz antworten, dass sie dieses Universum annehmen.

Johannes' Antwort vom 24.12.2026 auf [[NR-219]] ([[ADR-0152]]). Art-Net hat keine Adresse, an der alle Geräte eines Universums mithören; dafür fragt, wer sendet, im Netz danach, und jedes Gerät antwortet mit den Universen, die es annimmt. Welche das sind, sagt die Norm: alle, die es in seiner Antwort nennt.

```pycon
>>> band, = read('(DmxOut artnet :protocol :art-net :universe 4)')
>>> netz = {'10.0.0.7': [4], '10.0.0.8': [5], '10.0.0.9': [3, 4]}    # was jedes Gerät antwortet
>>> receivers(band, netz)
['10.0.0.7', '10.0.0.9']
```

Antwortet keines, geht nichts hinaus. Ein Gerät, das nicht antworten kann, braucht darum seine `:address`:

```pycon
>>> ohne, mit = read('''(DmxOut ohne :protocol :art-net :universe 4)
... (DmxOut mit :protocol :art-net :universe 4 :address "10.0.0.7")''')
>>> receivers(ohne, {'10.0.0.7': []}), receivers(mit, {'10.0.0.7': []})
([], ['10.0.0.7'])
```

Der Host fragt immer wieder, wie die Norm es vorschreibt: Ein Gerät, das erst während des Programms eingeschaltet wird, bekommt sein Licht, sobald es antwortet, und eines, das nicht mehr antwortet, bekommt keines mehr.

`(ok? licht)` ist wahr, auch wenn keines geantwortet hat und alles dunkel bleibt: Es sagt nur, ob der Host das Gerät offen hat ([[DEVICE-44]]), und dafür muss er fragen und senden können. Wer antwortet, erfährt das Programm nicht:

```fuga clean value=true effects=0.5->licht.front
(DmxOut licht :universe 1 :protocol :art-net :in [(front Float :at 1)])
(do (output licht.front 0.5) (ok? licht))
```

## Modell

```python
def takers(tree, net):
    """The addresses of the devices that answer that they take the universe of a DmxOut."""
    number = integer(options_of(tree)[':universe'])
    return [address for address, taken in net.items() if number in taken]


WITHOUT_ADDRESS['Art-Net'] = takers
```
