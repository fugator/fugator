---
type: rule
id: LIGHT-01
title: "Licht ohne Protokoll"
status: proposed
decisions:
  - "[[ADR-0152]]"
---
# LIGHT-01 Licht ohne Protokoll

> Ein `DmxOut` ohne `:protocol` sendet sACN.

Johannes' Antwort vom 24.12.2026 ([[ADR-0152]]). DMX kommt über das Netz auf zwei Arten zu den Lampen, als sACN (ANSI E1.31) oder als Art-Net, und ein Gerät versteht oft nur die, auf die es eingestellt ist. Steht nichts da, ist es sACN:

```pycon
>>> licht, = read('(DmxOut licht :universe 1 :in [(front Float :at 1)])')
>>> protocol_of(licht)
'sACN'
```

Steht in seinen Angaben noch ein Loch, sagt kein Satz, was es sendet:

```pycon
>>> licht, = read('(DmxOut licht :universe 1 :protocol _ :in [(front Float :at 1)])')
>>> protocol_of(licht)
Traceback (most recent call last):
    ...
NotModelled: holes: was licht neben seinem Loch sendet
```

An dem, was ein Programm rechnet, ändert das Protokoll nichts:

```fuga clean value=true effects=0.5->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(do (output licht.front 0.5) (ok? licht))
```

## Modell

```python
MORE_DEVICES['DmxOut'].left_out[':protocol'] = ':sacn'
PROTOCOLS = {':sacn': 'sACN'}      # by what stands behind :protocol


def protocol_of(tree):
    """The protocol with which a DmxOut sends."""
    if '_' in options_of(tree).values():
        not_modelled('holes', f'was {tree.items[1].text} neben seinem Loch sendet')
    return PROTOCOLS[options_of(tree)[':protocol']]
```
