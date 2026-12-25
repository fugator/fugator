---
type: rule
id: CUE-57
title: "Eine neue Liste"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`stands_anew` in [[CUE-52]] vergisst eine Liste, die fehlt; eine neue hat keinen `Stand` in [[99-cues]]"
---
# CUE-57 Eine neue Liste

> Eine Liste, die ein Swap neu bringt, hat keinen aktiven Cue.

Satz N57 ([[ADR-0170]]). Eine Liste, die weg war und wiederkommt, ist neu:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues M (Cue 1 :set {w 0.25}) (Cue 2 :set {w 0.5}))
... (control w)
... ;; @ 0 (Go M)
... ;; @ 8 (Go M)'''
>>> over_swaps(text, 6, 2, '(Control w :default 0.0 :range [0 1]) (control w)', 3, text)
[0.0, 0.25, 0.25, 0.25, 0.25, 0.25]
>>> over_swaps(text, 6, 2, text)
[0.0, 0.25, 0.25, 0.25, 0.25, 0.5]
```
