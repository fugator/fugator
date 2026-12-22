---
type: rule
id: DEVICE-89
title: "Ein Kanal außerhalb oder doppelt"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-GERAET-02
---
# DEVICE-89 Ein Kanal außerhalb oder doppelt

> Liegt ein Kanal eines Eintrags nicht zwischen 1 und 512 oder in zwei Einträgen zugleich, meldet der Prüfer `E-GERAET-02`.

Satz N89 zu P14 ([[ADR-0124]]). Zwei Lampen auf einem Kanal streiten sich; der Prüfer nennt die zweite.

```fuga finding=E-GERAET-02@2
(DmxOut licht :universe 1 :in [(wand Color :at 1)
  (front Float :at 3)])
(ok? licht)
```
```fuga clean value=true
(DmxOut licht :universe 1 :in [(wand Color :at 1)
  (front Float :at 4)])
(ok? licht)
```
```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 1 :in [(front Float :at 0)])
(ok? licht)
```
```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 1 :in [(front Float :at -3)])
(ok? licht)
```
```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 1 :in [(wand Color :at 511)])
(ok? licht)
```
```fuga clean value=true
(DmxOut licht :universe 1 :in [(wand Color :at 510)])
(ok? licht)
```

## Modell

```python
@rule('DEVICE-89')
def channel_taken(facts):
    for d in facts.notes.get('devices', []):
        taken_ = set()
        for e in own_entries(d) or () if d.items[0].text == 'DmxOut' and not list(option_faults(d)) else ():
            here = set(channels_of(e)) if e.get(':at') is not None else set()
            if here & taken_ or here and not (1 <= min(here) and max(here) <= 512):
                yield Finding('E-GERAET-02', e.node.line, f'die Kanäle {min(here)} bis {max(here)} liegen nicht zwischen 1 und 512 oder in einem anderen Eintrag')
            taken_ |= here
```
