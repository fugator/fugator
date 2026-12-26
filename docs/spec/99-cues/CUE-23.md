---
type: rule
id: CUE-23
title: "Was zuletzt geschah"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`put` und `by_hand` in [[99-cues]] schreiben beide in `faders`, wie das Drehbuch; `fader_of` in [[SRC-16]] nimmt die letzte Bewegung"
---
# CUE-23 Was zuletzt geschah

> Ein Cue bewegt den Fader eines Controls wie eine Hand; es gilt, was ihn zuletzt bewegt hat.

Satz N23 zu F2 ([[ADR-0170]]). Antwort A der zweiten Karte, „Der Cue, bis du wieder drehst“: Der Cue nimmt den Fader von dort mit, wo die Hand ihn gelassen hat, und bewegt sie ihn wieder, hat sie ihn wieder. Die Hand steht auf 0.5, der Sturm kommt bei `k` = 4 in einer Zehntelsekunde, und bei `k` = 12 greift sie noch einmal ein:

```fuga clean value=0.0,0.5,0.5,0.5250000357627869,0.574999988079071,0.625,0.675000011920929,0.25,0.25
(Control wobble :default 0.0 :range [0 1])
(Cues Main
  (Cue 1 "Einlass" :set {wobble 0.0})
  (Cue 2 "Sturm"   :set {wobble 0.8} :fade 0.1))
(control wobble)
;; @ 0 (Go Main)
;; @ 1 wobble 0.5
;; @ 4 (Go Main)
;; @ 12 wobble 0.25
```

Ebenso zwei Listen am selben Control (P4):

```fuga clean value=0.0,0.25,1.0,0.5,0.5
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.25}) (Cue 2 :set {w 0.5}))
(Cues L (Cue 1 :set {w 1.0}))
(control w)
;; @ 0 (Go M)
;; @ 2 (Go L)
;; @ 4 (Go M)
```
