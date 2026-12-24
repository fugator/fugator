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

> Ein `DmxOut` mit `:protocol :art-net` sendet Art-Net.

Johannes' Antwort vom 24.12.2026 ([[ADR-0152]]). So steht es schon im Korpus, in `09-licht`, `28-ledraum` und `venue-tour`:

```pycon
>>> band, = read('(DmxOut artnet :protocol :art-net :universe 4)')
>>> protocol_of(band)
'Art-Net'
```

```fuga clean value=true effects=0.5->licht.front
(DmxOut licht :universe 1 :protocol :art-net :address "10.0.0.7" :in [(front Float :at 1)])
(do (output licht.front 0.5) (ok? licht))
```

## Modell

```python
PROTOCOLS[':art-net'] = 'Art-Net'
```
