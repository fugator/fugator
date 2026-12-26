---
type: rule
id: CUE-15
title: "Der nächste Cue"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-15 Der nächste Cue

> `(Go l)` macht den Cue aktiv, der in der Liste `l` auf den aktiven folgt, und den ersten, wenn keiner aktiv ist.

Satz N15 ([[ADR-0170]]). „Folgt“ meint die Reihenfolge im Text ([[CUE-04]]); nach einem Sprung geht es von dort weiter:

```fuga clean value=0.0,0.0,0.25,0.5,0.25,0.75,1.0,1.0
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.25}) (Cue 2 :set {w 0.5}) (Cue 3 :set {w 0.75}) (Cue 4 :set {w 1.0}))
(control w)
;; @ 2 (Go M)
;; @ 4 (Go M)
;; @ 6 (Go M :cue 1)
;; @ 8 (Go M :cue 3)
;; @ 10 (Go M)
```

## Modell

```python
def next_cue(tree, stand, key):
    """The cue that a Go makes active: the one it names, else the first behind the active; None where there is none."""
    cues = {cue.key: cue for cue in cues_of(tree)} if tree is not None else {}
    keys = list(cues)
    if key is not None:
        return cues.get(key)
    following = keys if stand.cue is None else keys[keys.index(stand.cue) + 1:] if stand.cue in cues else [k for k in stand.after if k in cues]    # CUE-55
    return cues[following[0]] if following else None
```
