---
type: rule
id: DEVICE-65
title: "Mehrmals im selben Tick"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`stands` in [[DEVICE-62]]"
---
# DEVICE-65 Mehrmals im selben Tick

> Gibt ein Tick mehrmals an denselben Ausgang aus, gilt das Letzte in der Folge von [[EFFECT-14]].

Satz N65 zu F5 ([[ADR-0124]]). Wer drei Lampen verschieden will, gibt einmal eine Liste aus ([[DEVICE-83]]). Hier gehen drei `output` an denselben Ausgang, und es gilt das letzte: Alle drei Lampen stehen auf 255. `effects=` nennt, was das Programm tut, nicht was die Lampe zeigt.

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(reihe Float :at 1 :count 3)])
... (for-each [x (list 0.2 0.4 1.0)] (output licht.reihe (list x x x)))''', 1)
>>> len(islands.given['licht.reihe']), str(stands(islands, 'licht.reihe', 0)), channels(islands, 'licht', 0)[:4]
(3, '[1.0|1.0|1.0]', [255, 255, 255, 0])
```
```fuga clean value=() effects=0.5->licht.front;1.0->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(do (output licht.front 0.5) (output licht.front 1.0))
```

Dieselben drei als Wirkungen des Programms:

```fuga clean value=() effects=[0.20000000298023224|0.20000000298023224|0.20000000298023224]->licht.reihe;[0.4000000059604645|0.4000000059604645|0.4000000059604645]->licht.reihe;[1.0|1.0|1.0]->licht.reihe
(DmxOut licht :universe 1 :in [(reihe Float :at 1 :count 3)])
(for-each [x (list 0.2 0.4 1.0)] (output licht.reihe (list x x x)))
```
