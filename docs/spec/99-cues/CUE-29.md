---
type: rule
id: CUE-29
title: "Wer die Gewichte liest"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-29 Wer die Gewichte liest

> Die Gewichte liest, wer `(control c)` oder `(port show c)` geradewegs als erstes Argument eines `xfade` ohne `:time` schreibt.

Satz N29 zu W2 ([[ADR-0170]]). So schreiben es alle Programme schon. Auch `(port show c)` liest sie; ein `xfade` mit `:time` nimmt den einfachen Wert und blendet in seiner eigenen Zeit (Z3), und unter einem Namen ist es der einfache Wert ([[CUE-61]]):

```fuga finding=W-HINWEIS-35@5,W-HINWEIS-35@6,W-HINWEIS-36@9 value=[0.0|0.0|0.0],[0.0|0.0|0.0],[0.0833333358168602|0.3333333432674408|1.0],[0.25|0.6666666865348816|1.0],[0.4166666865348816|1.0|1.0],[0.5833333134651184|1.0|1.0],[0.75|1.0|1.0],[0.9166666865348816|1.0|1.0],[1.0|1.0|1.0]
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Cues Abend
  (Cue 1 "Intro" :set {szene (Intro)})
  (Cue 2 "Drop"  :set {szene (Drop)} :fade 0.1)
  (Cue 3 "Break" :set {szene (Break)} :fade 0.05))
[(xfade (port show szene) ((Intro) 0.0) (_ 1.0))
 (xfade (control szene) :time 0.05 ((Intro) 0.0) (_ 1.0))
 (let [s (control szene)] (xfade s ((Intro) 0.0) (_ 1.0)))]
;; @ 0 (Go Abend)
;; @ 2 (Go Abend)
```

Auch eine Island liest sie:

```pycon
>>> text = '''(defenum Szene (Intro) (Drop) (Break))
... (Control szene :default (Intro))
... (Cues Abend
...   (Cue 1 "Intro" :set {szene (Intro)})
...   (Cue 2 "Drop"  :set {szene (Drop)} :fade 0.1)
...   (Cue 3 "Break" :set {szene (Break)} :fade 0.05))
... (defisland a :tick 60 (xfade (control szene) ((Intro) 0.0) (_ 1.0)))
... ;; @ 0 (Go Abend)
... ;; @ 2 (Go Abend)'''
>>> [round(x, 3) for x in island_values(text, 'a', 9)]
[0.0, 0.0, 0.083, 0.25, 0.417, 0.583, 0.75, 0.917, 1.0]
```

## Modell

```python
def control_read(node):
    """The name of the control whose value (control c) or (port show c) is; None for anything else."""
    words = [text_of(x) for x in node.items] if is_call(node) else []
    if words[:1] == ['control'] and len(words) > 1:
        return words[1]
    return words[2] if words[:2] == ['port', 'show'] and len(words) > 2 else None


def weighed(node, value, run):
    """The cases an xfade without :time gets of its first argument: of a control the weights show sent last."""
    name, turn = control_read(node), run.island
    letter = last_arrived(turn, 'show', (name, WEIGHTS)) if name is not None and turn is not None and turn.islands is not None else None
    return READ[0](((value, 1.0),) if letter is None else letter.value, run)


WEIGHED[0] = weighed
```
