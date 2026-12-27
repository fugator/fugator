---
type: rule
id: CUE-53
title: "Wie lange ein Swap blendet"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-53 Wie lange ein Swap blendet

> Ohne `:update-fade` sind es 0.5 Sekunden.

Satz N53 zu F6 ([[ADR-0170]]). Beim Tippen sieht man gleich, was man getan hat, und das Publikum sieht keinen Sprung. Eine halbe Sekunde sind 30 Ticks von `main`. Wer es anders will, schreibt `:update-fade`; es zählt die Angabe der neuen Fassung:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues M (Cue 1 :set {w 0.8}))
... (control w)
... ;; @ 0 (Go M)'''
>>> v = over_swaps(text, 35, 2, text.replace('0.8', '0.5'))
>>> [round(v[k], 3) for k in (1, 2, 17, 31, 32, 33)]
[0.8, 0.8, 0.655, 0.515, 0.505, 0.5]
>>> new = text.replace('0.8', '0.5').replace('Cues M', 'Cues M :update-fade 0.1')
>>> [round(x, 3) for x in over_swaps(text, 10, 2, new)]
[0.0, 0.8, 0.8, 0.775, 0.725, 0.675, 0.625, 0.575, 0.525, 0.5]
```

## Modell

```python
def update_seconds(islands, tree, k):
    """How long what a swap changes takes."""
    lasts = None if update_fade(tree) is None else finite_or_none(islands, update_fade(tree), k)
    return 0.5 if lasts is None else lasts
```
