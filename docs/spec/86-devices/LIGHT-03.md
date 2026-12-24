---
type: rule
id: LIGHT-03
title: "Licht mit Art-Net"
status: proposed
decisions:
  - "[[ADR-0152]]"
implementation: "`protocol_of` in [[LIGHT-01]]"
---
# LIGHT-03 Licht mit Art-Net

> Art-Net gibt es mit `:protocol :art-net`.

Johannes' Antwort vom 24.12.2026 ([[ADR-0152]]). So steht es schon im Korpus, in `28-ledraum`:

```pycon
>>> band, = read('(DmxOut artnet :protocol :art-net :universe 4)')
>>> protocol_of(band)
'Art-Net'
```

```fuga clean value=true effects=0.5->licht.front
(DmxOut licht :universe 1 :protocol :art-net :in [(front Float :at 1)])
(do (output licht.front 0.5) (ok? licht))
```

Was ein anderes Wort hinter `:protocol` heißt, sagt kein Satz. Der Prüfer liest es nicht, und womit der Host dann sendet, sagt das Modell nicht:

```pycon
>>> licht, = read('(DmxOut licht :universe 1 :protocol :artnet :in [(front Float :at 1)])')
>>> protocol_of(licht)
Traceback (most recent call last):
    ...
NotModelled: signatures: :protocol :artnet an licht
```

## Modell

```python
PROTOCOLS[':art-net'] = 'Art-Net'
```
