---
type: rule
id: CUE-18
title: "Wann ein Go wirkt"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`desk_sends` in [[99-cues]] führt ein `Go` in dem Tick von `show` aus, dessen Zeile es ist, bevor `show` sendet"
---
# CUE-18 Wann ein Go wirkt

> Ein `Go` wirkt in dem Tick von `show`, in dem es ankommt.

Satz N18 ([[ADR-0170]]). Wie ein Fader ([[SRC-16]]): Was bei `k` = 2 geschieht, liest eine Island mit 120 Hz in Tick 3 und `main` mit 60 Hz in Tick 2 ([[ISLAND-03]]):

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues M (Cue 1 :set {w 0.5}))
... (defisland a :tick 120 (control w))
... (control w)
... ;; @ 2 (Go M)'''
>>> island_values(text, 'a', 5), island_values(text, 'main', 4)
([0.0, 0.0, 0.0, 0.5, 0.5], [0.0, 0.0, 0.5, 0.5])
```
