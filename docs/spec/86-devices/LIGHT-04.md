---
type: rule
id: LIGHT-04
title: "sACN beim Namen"
status: interpretation
source: "Auslegung zu ADR-0152: Die Karte nannte für Art-Net `:art-net` und für sACN kein Wort"
implementation: "`protocol_of` in [[LIGHT-01]]"
---
# LIGHT-04 sACN beim Namen

> `:protocol :sacn` ist dasselbe wie kein `:protocol`.

Eine Auslegung: Die Karte zu [[ADR-0152]] nannte nur das Wort für Art-Net. Wer das eine hinschreiben kann ([[LIGHT-03]]), will auch das andere hinschreiben können, und klein geschrieben wie dort heißt es `:sacn`.

```pycon
>>> licht, = read('(DmxOut licht :universe 1 :protocol :sacn :in [(front Float :at 1)])')
>>> protocol_of(licht)
'sACN'
```

## Modell

```python
PROTOCOLS[':sacn'] = 'sACN'
```
