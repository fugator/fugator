---
type: rule
id: CUE-55
title: "Go nach einem gelöschten Cue"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`next_cue` in [[CUE-15]] sucht dann unter den Cues, die `Stand.after` in [[99-cues]] sich aus der alten Fassung merkt"
---
# CUE-55 Go nach einem gelöschten Cue

> `(Go l)` macht dann den ersten Cue aktiv, der in der alten Fassung auf ihn folgte und noch da ist.

Satz N55 zu F10 ([[ADR-0170]]). Cue 2 steht und verschwindet; das nächste `Go` ist Cue 3, und fehlt auch der, Cue 4. Fehlt jeder, der auf ihn folgte, geschieht nichts, wie nach dem letzten Cue ([[CUE-17]]), auch wenn dahinter neue dazugekommen sind; zu ihnen geht es mit `(Go M :cue 5)`:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues M (Cue 1 :set {w 0.1}) (Cue 2 :set {w 0.2}) (Cue 3 :set {w 0.3}) (Cue 4 :set {w 0.4}))
... (control w)
... ;; @ 0 (Go M :cue 2)
... ;; @ 8 (Go M)'''
>>> [round(x, 3) for x in over_swaps(text, 7, 2, text.replace('(Cue 2 :set {w 0.2}) ', ''))]
[0.0, 0.2, 0.2, 0.2, 0.2, 0.3, 0.3]
>>> [round(x, 3) for x in over_swaps(text, 7, 2, text.replace('(Cue 2 :set {w 0.2}) (Cue 3 :set {w 0.3}) ', ''))]
[0.0, 0.2, 0.2, 0.2, 0.2, 0.4, 0.4]
>>> [round(x, 3) for x in over_swaps(text, 7, 2, text.replace('(Cue 2 :set {w 0.2}) (Cue 3 :set {w 0.3}) (Cue 4 :set {w 0.4})', ''))]
[0.0, 0.2, 0.2, 0.2, 0.2, 0.2, 0.2]
>>> new = text.replace('(Cue 2 :set {w 0.2}) (Cue 3 :set {w 0.3}) (Cue 4 :set {w 0.4})', '(Cue 5 :set {w 0.5})')
>>> [round(x, 3) for x in over_swaps(text, 7, 2, new)]
[0.0, 0.2, 0.2, 0.2, 0.2, 0.2, 0.2]
```
