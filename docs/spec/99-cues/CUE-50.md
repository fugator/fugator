---
type: rule
id: CUE-50
title: "Was unter Panic weitergeht"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`goes_dark` in [[CUE-49]] nimmt nur Bild und Ton weg; am Lauf ändert `panic` in [[CUE-46]] nichts weiter"
---
# CUE-50 Was unter Panic weitergeht

> Das Programm rechnet dabei weiter, Cues, Regler und Tasten wirken, und Licht und Nachrichten gehen hinaus.

Satz N50 zu F5 ([[ADR-0170]]). Im Dunkeln zählt das Programm weiter, ein Regler und eine Taste wirken, und das Licht bleibt, damit auf der Bühne niemand im Finstern steht:

```fuga clean value=[1.0|0.0|0.0],[2.0|0.0|0.0],[3.0|0.1666666716337204|0.0],[4.0|0.5|0.5],[5.0|0.8333333730697632|0.5]
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 1.0} :fade 0.05))
[(let [n (+ (prev n 0.0) 1.0)] n) (control w) (control h)]
;; @ 0 (Panic)
;; @ 2 (Go M)
;; @ 4 h 0.5
```

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(front Float :at 1)])
... (OscOut saal :address "10.0.0.5" :port 9000)
... (Cues M (Cue 1 :do [(Send saal (osc "/an"))]))
... (output licht.front 0.5)
... ;; @ 0 (Panic)
... ;; @ 2 (Go M)''', 3)
>>> goes_out(islands, 'licht.front', SHOW.time(3)), len(islands.given['saal'])
(0.5, 1)
```
