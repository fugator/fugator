---
type: rule
id: DEVICE-83
title: "Mehrere Lampen hintereinander"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-83 Mehrere Lampen hintereinander

> Ein Eintrag mit `:count n` steht für n Lampen auf den Kanälen hintereinander und nimmt eine Liste seines Typs, je Lampe ein Element.

Satz N83 zu F6, P13 ([[ADR-0124]]). `(par Color :at 1 :count 12)` belegt die Kanäle 1 bis 36.

```pycon
>>> licht, = read('(DmxOut licht :universe 1 :in [(par Color :at 1 :count 12) (front Float :at 40) (reihe Int :at 41 :count 3)])')
>>> [(channels_of(e)[0], channels_of(e)[-1]) for e in own_entries(licht)]
[(1, 36), (40, 40), (41, 43)]
>>> islands = run_until('(DmxOut licht :universe 1 :in [(reihe Float :at 1 :count 3)])\n(output licht.reihe (list 0.2 0.4 1.0))', 1)
>>> channels(islands, 'licht', 0)[:4]
[51, 102, 255, 0]
```
```fuga clean value=() effects=[0.5]->licht.reihe
(DmxOut licht :universe 1 :in [(reihe Float :at 1 :count 1)])
(output licht.reihe (list 0.5))
```
```fuga finding=E-TYP-07@2
(DmxOut licht :universe 1 :in [(reihe Float :at 1 :count 3)])
(output licht.reihe 0.5)
```
```fuga finding=E-TYP-06@2
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(output licht.front (list 0.5))
```

## Modell

```python
def channels_of(entry):
    """The channels of a lamp, or of the lamps an entry with :count stands for."""
    first, count = (1 if entry.get(word) is None else int(entry.get(word).text) for word in (':at', ':count'))
    return range(first, first + count * LAMP_TYPES.get(text_of(entry.type), 1))
```
