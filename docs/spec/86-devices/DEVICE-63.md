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

Auch ohne Angabe kann ein `:fallback` gelten: Im Modus `:installation` ist „die Vorgabe dort“ nach `ne-abschluss.md` 6.3 Punkt 2 „die Kette `[:last-frame 30.0 :black]`“; ein Bild bleibt dort also 30 Sekunden stehen und blendet dann nach Schwarz. Der Satz nimmt das nicht zurück. Modi kennt das Modell nicht; hier gilt, was in `:develop`, `:rehearsal` und `:show` ohne Angabe gilt.

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(front Float :at 1)])
... (let [n (+ (prev n 0) 1)] (when (< n 3) (output licht.front (if (= n 1) 1.0 0.5))))''', 60)
>>> [stands(islands, 'licht.front', SHOW.time(k)) for k in (0, 2, 4, 118)]
[1.0, 0.5, 0.5, 0.5]
```

Auch nach einem Swap, der nichts mehr an die Lampe ausgibt:

```pycon
>>> licht = '(DmxOut licht :universe 1 :in [(front Float :at 1)])\n'
>>> s = begin(read(licht + '(output licht.front 0.5)'), {})
>>> for k in range(2):
...     if k == 1:
...         s = SWAPS[0](s, read(licht + '1'), False)
...     ticks = next_instant(s.islands, s.cells, s.done)
>>> ticks, stands(s.islands, 'licht.front', SHOW.time(9))
([('main', 1, [])], 0.5)
```
