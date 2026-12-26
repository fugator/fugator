---
type: rule
id: CUE-03
title: "Der Titel"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`cue_of` in [[99-cues]] überspringt einen Text hinter dem Namen"
---
# CUE-03 Der Titel

> Der Titel eines Cues darf fehlen und ändert nichts an dem, was ein Programm rechnet.

Satz N3 ([[ADR-0170]]). Er steht für die, die am Pult sitzen:

```fuga clean value=0.0,0.5,0.75,0.75
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.5}) (Cue 2 "Sturm" :set {w 0.75}))
(control w)
;; @ 0 (Go M)
;; @ 2 (Go M)
```
