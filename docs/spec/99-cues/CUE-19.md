---
type: rule
id: CUE-19
title: "Was ein Cue setzt"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-19 Was ein Cue setzt

> Ein Cue setzt, was das Preset hinter `:recall` hat, und darüber, was hinter `:set` steht.

Satz N19 zu P2 ([[ADR-0170]]). `:recall` ruft einen Look, `:set` ändert einzelne Werte daran:

```fuga clean value=[0.0|0.0|0.0],[0.0|0.0|0.0],[0.800000011920929|0.4000000059604645|0.5],[0.800000011920929|0.4000000059604645|0.5]
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Control g :default 0.0)
(Presets Looks (Preset sturm {w 0.8 h 0.1}))
(Cues M (Cue 1 :set {h 0.4 g 0.5} :recall sturm))
[(control w) (control h) (control g)]
;; @ 2 (Go M)
```

## Modell

```python
def set_by(cue, trees):
    """{control: the expression of its value} that a cue sets itself."""
    name = cue.said[':recall'].text if ':recall' in cue.said else None
    look = [pair for p, called, pairs in presets_in(trees) if called.text == name for pair in pairs]
    return {c.text: value for c, value in look + list(braces(cue.said.get(':set')) or ())}
```
