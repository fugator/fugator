---
type: rule
id: CUE-63
title: "Eine Blendzeit, die scheitert"
status: proposed
decisions:
  - "[[ADR-0177]]"
implementation: "`go_to` in [[99-cues]] und `update_seconds` in [[CUE-53]] nehmen dann, was ohne die Angabe gilt"
---
# CUE-63 Eine Blendzeit, die scheitert

> Hat die Zeit hinter `:fade` oder `:update-fade` keinen Wert oder einen, der nicht endlich ist, gilt die Angabe, als stünde sie nicht da.

Satz N2 ([[ADR-0177]]), die Antwort auf [[NR-238]]. Ein Cue ohne `:fade` springt, und so springt auch dieser; was hinter `:then` steht, kommt gleich:

```fuga clean value=[0.0|0.0],[0.5|1.0],[0.5|1.0]
(defisland a :tick 120 :in [(x Float :init 0.0)] :out [(n Float :init 0.0)]
  (send x -> n))
(Control w :default 0.0)
(Cues M (Cue 1 :set {w 0.5} :fade (/ 0.0 0.0) :then [(Send a x 1.0)]))
[(control w) (port a n)]
;; @ 0 (Go M)
```

Ohne `:update-fade` blendet ein Swap in einer halben Sekunde ([[CUE-53]]), und so auch hier:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues M (Cue 1 :set {w 0.8}))
... (control w)
... ;; @ 0 (Go M)'''
>>> v = over_swaps(text, 35, 2, text.replace('0.8', '0.5').replace('Cues M', 'Cues M :update-fade (at! [1.0] 4)'))
>>> [round(v[k], 3) for k in (1, 2, 17, 31, 32, 33)]
[0.8, 0.8, 0.655, 0.515, 0.505, 0.5]
```
