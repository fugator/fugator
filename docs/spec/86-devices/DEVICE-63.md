---
type: rule
id: DEVICE-63
title: "Bild und Licht bleiben stehen"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`stands` in [[DEVICE-62]]"
---
# DEVICE-63 Bild und Licht bleiben stehen

> Ein Ausgang für Bild oder Licht bleibt bei dem, was zuletzt an ihn ausgegeben wurde, solange kein `:fallback` etwas anderes sagt.

Satz N63 zu F5, 6.3 ([[ADR-0124]]). So steht es für Geräte in NE 6.3: „Strom mit Zustand: Bild nach außen (NDI, Spout), DMX“. `:fallback` bringt ein anderes Paket (Kasten `fallback` in [[86-devices]]).

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(front Float :at 1)])
... (let [n (+ (prev n 0) 1)] (when (< n 3) (output licht.front (if (= n 1) 1.0 0.5))))''', 60)
>>> [stands(islands, 'licht.front', SHOW.time(k)) for k in (0, 2, 4, 118)]
[1.0, 0.5, 0.5, 0.5]
```
