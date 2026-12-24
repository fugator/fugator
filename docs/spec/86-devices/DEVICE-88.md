---
type: rule
id: DEVICE-88
title: "Ein Kanal, an den niemand etwas ausgab"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`channels` in [[DEVICE-84]]"
---
# DEVICE-88 Ein Kanal, an den niemand etwas ausgab

> Ein Kanal, an den noch nichts ausgegeben ist, steht auf 0.

Satz N88 zu P13 ([[ADR-0124]]).

```pycon
>>> islands = run_until('(DmxOut licht :universe 1 :in [(front Float :at 512)])\n1', 1)
>>> len(channels(islands, 'licht', 0)), set(channels(islands, 'licht', 0))
(512, {0})
>>> islands = run_until('(DmxOut licht :universe 1 :in [(front Float :at 512)])\n(output licht.front 1.0)', 1)
>>> channels(islands, 'licht', 0)[-2:]
[0, 255]
```
