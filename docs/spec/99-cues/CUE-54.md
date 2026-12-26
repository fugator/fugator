---
type: rule
id: CUE-54
title: "Der aktive Cue fehlt"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`stands_anew` in [[CUE-52]] bewegt nur etwas, wo der aktive Cue noch da ist; `desk_after_swap` in [[99-cues]] nimmt Fader und Blenden mit"
---
# CUE-54 Der aktive Cue fehlt

> Fehlt der aktive Cue in der neuen Fassung, bewegt das keinen Fader.

Satz N54 zu F10 ([[ADR-0170]]). Aufräumen im Text ändert nichts auf der Wand. Cue 2 steht und verschwindet; eine Blende läuft zu Ende. Ebenso, wenn die ganze Liste geht:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues M (Cue 1 :set {w 0.0}) (Cue 2 :set {w 0.8} :fade 0.1) (Cue 3 :set {w 0.4}))
... (control w)
... ;; @ 0 (Go M)
... ;; @ 2 (Go M)'''
>>> without = text.replace(' (Cue 2 :set {w 0.8} :fade 0.1)', '')
>>> over_swaps(text, 12, 4, without) == over_swaps(text, 12)
True
>>> over_swaps(text, 12, 4, '(Control w :default 0.0 :range [0 1]) (control w)') == over_swaps(text, 12)
True
```

Die Liste merkt sich, wo sie stand. Kommt der Cue mit einem späteren Swap wieder, ist er wieder der aktive, und was sich an ihm geändert hat, gilt:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues M :update-fade 0.0 (Cue 1 :set {w 0.0}) (Cue 2 :set {w 0.8}) (Cue 3 :set {w 0.4}))
... (control w)
... ;; @ 0 (Go M :cue 2)'''
>>> [round(x, 3) for x in over_swaps(text, 6, 2, text.replace(' (Cue 2 :set {w 0.8})', ''), 4, text.replace('0.8', '0.6'))]
[0.0, 0.8, 0.8, 0.8, 0.8, 0.6]
```
