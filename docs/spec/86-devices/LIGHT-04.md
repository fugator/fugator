---
type: rule
id: LIGHT-04
title: "sACN beim Namen"
status: interpretation
source: "Auslegung zu ADR-0152: Die Karte nannte für Art-Net `:art-net` und für sACN kein Wort"
implementation: "`protocol_of` in [[LIGHT-01]]; was ohne die Angabe gilt, steht in `MORE_DEVICES` in [[86-devices]]"
---
# LIGHT-04 sACN beim Namen

> `:protocol :sacn` ist dasselbe wie kein `:protocol`.

Eine Auslegung: Die Karte zu [[ADR-0152]] nannte nur das Wort für Art-Net. Wer das eine hinschreiben kann ([[LIGHT-03]]), will auch das andere hinschreiben können, und klein geschrieben wie dort heißt es `:sacn`.

```pycon
>>> licht, = read('(DmxOut licht :universe 1 :protocol :sacn :in [(front Float :at 1)])')
>>> protocol_of(licht)
'sACN'
```

Schreibt ein Swap es dazu, öffnet der Host das Gerät darum nicht neu, wie bei jeder Angabe, die dasteht wie das, was ohne sie gilt ([[DEVICE-54]]); wechselt das Protokoll, schon:

```pycon
>>> ohne, mit, anders = (read(f'(DmxOut licht :universe 1 {word} :in [(front Float :at 1)])')[0] for word in ('', ':protocol :sacn', ':protocol :art-net'))
>>> opening(ohne, {}) == opening(mit, {}), opening(ohne, {}) == opening(anders, {})
(True, False)
```
