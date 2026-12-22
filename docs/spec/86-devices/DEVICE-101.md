---
type: rule
id: DEVICE-101
title: "Ein Ausgabegerät kommt wieder"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`stands` in [[DEVICE-62]]"
---
# DEVICE-101 Ein Ausgabegerät kommt wieder

> Kommt ein Gerät für Bild oder Licht wieder, bekommt es zuerst, was zuletzt an es ausgegeben wurde.

Satz N101 zu P12 ([[ADR-0124]]). Das ist, was `stands` und `channels` für die Zeit der Rückkehr geben; dass das Gerät weg war, ändert daran nichts ([[DEVICE-100]]):

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(front Float :at 1)])
... (let [n (+ (prev n 0) 1)] (when (< n 3) (output licht.front (if (= n 1) 1.0 0.5))))
... ;; @ 1 licht :gone
... ;; @ 6 licht :back''', 5)
>>> channels(islands, 'licht', SHOW.time(6))[0]
128
```
