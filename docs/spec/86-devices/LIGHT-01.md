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

An dem, was ein Programm rechnet, ändert das Protokoll nichts:

```fuga clean value=true effects=0.5->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(do (output licht.front 0.5) (ok? licht))
```

## Modell

```python
PROTOCOLS = {None: 'sACN'}      # by what stands behind :protocol; None where the DmxOut has none


def protocol_of(tree):
    """The protocol with which a DmxOut sends."""
    written = option(read_parts(tree, 1)[1], ':protocol')
    word = None if written is None else text_of(written)
    if word not in PROTOCOLS:
        not_modelled('signatures', f':protocol {word} an {given_name(tree)}')
    return PROTOCOLS[word]
```
