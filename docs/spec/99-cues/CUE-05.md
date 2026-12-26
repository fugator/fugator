---
type: rule
id: CUE-05
title: "Zweimal derselbe Cue"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-CUE-01
---
# CUE-05 Zweimal derselbe Cue

> Haben zwei Cues einer Liste dasselbe erste Argument, meldet der Prüfer am zweiten `E-CUE-01`.

Satz N5 zu P3 ([[ADR-0170]]). Sonst wüsste niemand, wohin `(Go M :cue 1)` geht. Zwei Listen dürfen denselben Namen für einen Cue haben:

```fuga finding=E-CUE-01@4,E-CUE-01@5 open=library
(Control w :default 0.0 :range [0 1])
(Cues M
  (Cue 1 :set {w 0.25})
  (Cue 1 :set {w 0.5})
  (Cue 1 :start [puls]))
(Cues L (Cue 1 :set {w 0.75}))
```

```fuga finding=E-CUE-01@1
(Cues M (Cue 1) (Cue 1))
```

Zwei Cues mit verschiedenen Nummern stören sich nicht, auch wenn die Zahl dieselbe ist ([[CUE-02]]):

```fuga clean
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.25}) (Cue 1.0 :set {w 0.5}))
```

## Modell

```python
def keys_in(tree):
    """(the Cue, how it is called) of a list, also of one that is written otherwise (FIND-12)."""
    return [(cue, text_of(cue.items[1])) for cue in tree.items[2:] if is_form(cue, 'Cue') and len(cue.items) > 1 and names_a_cue(cue.items[1])]


@rule('CUE-05')
def cue_twice(facts):
    for tree in lists_of(facts.top, 'Cues'):
        for cue, key in later_ones(keys_in(tree)):
            yield Finding('E-CUE-01', cue.line, f'die Liste {tree.items[1].text} hat schon einen Cue {key}')
```
