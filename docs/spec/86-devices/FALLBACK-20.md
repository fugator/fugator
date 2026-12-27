---
type: rule
id: FALLBACK-20
title: "Lampen, an die niemand mehr sendet"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`when_play_ends` in [[FALLBACK-19]] sagt, was gilt; wer an ein Universum sendet, weiß der Host"
---
# FALLBACK-20 Lampen, an die niemand mehr sendet

> Sendet nach einem Swap oder mit einer anderen Show kein Gerät mehr an ein Universum, gilt an seinen Lampen, was am Ende von `play` gilt ([[FALLBACK-19]]).

Zu #895, Punkt 5 und 6 ([[ADR-0176]]). Die alte Show hatte eine Nebelmaschine an einem Universum, das die neue nicht kennt. Über Art-Net liefe sie weiter, und in der neuen gibt es keinen Namen mehr, mit dem jemand sie abstellen könnte. Darum schickt der Host beim Wechsel noch einmal, was auch am Ende von `play` hinausgeht:

```pycon
>>> alt = '(DmxOut decke :universe 4 :protocol :art-net :address "10.0.0.7" :in [(nebel Float :at 1 :fallback [:hold 2.0 (value 0.0)]) (saal Float :at 2)])'
>>> [when_play_ends(alt, f'decke.{lampe}') for lampe in ('nebel', 'saal')]
['(value 0.0)', ':hold']
```

Sendet die neue Fassung an dasselbe Universum und nennt nur diese eine Lampe nicht mehr, steht ihr Kanal auf 0 wie jeder, an den nichts ausgegeben ist ([[DEVICE-88]]):

```pycon
>>> neu = run_until('(DmxOut b :universe 1 :in [(saal Float :at 1)])\n(output b.saal 1.0)', 1)
>>> channels(neu, 'b', 0)[:2]
[255, 0]
```
