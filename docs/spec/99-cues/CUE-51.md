---
type: rule
id: CUE-51
title: "Was über einen Swap weiterläuft"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-51 Was über einen Swap weiterläuft

> Was ein Swap am Stand einer Liste nicht ändert, läuft über ihn weiter: ihr aktiver Cue, jeder Fader, den ein Cue oder eine Hand bewegt hat, jede Blende und Panic.

Satz N51, aus B2 ([[ADR-0170]]). Derselbe Text noch einmal gespeichert, mitten in der Blende aus [[CUE-24]]:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues M (Cue 1 :set {w 0.0}) (Cue 2 :set {w 0.8} :fade 0.1))
... (control w)
... ;; @ 0 (Go M)
... ;; @ 2 (Go M)'''
>>> over_swaps(text, 10, 4, text) == over_swaps(text, 10)
True
```

Ein Fader, den eine Hand bewegt hat, bleibt, wenn sich daneben ein Wert ändert, und das nächste `Go` geht vom aktiven Cue weiter:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Control h :default 0.0 :range [0 1])
... (Cues M :update-fade 0.0 (Cue 1 :set {w 0.25 h 0.0}) (Cue 2 :set {w 0.75}))
... [(control w) (control h)]
... ;; @ 0 (Go M)
... ;; @ 2 w 0.6
... ;; @ 10 (Go M)'''
>>> [str(v) for v in over_swaps(text, 8, 3, text.replace('h 0.0}', 'h 0.5}'))]
['[0.0|0.0]', '[0.25|0.0]', '[0.6000000238418579|0.0]', '[0.6000000238418579|0.0]', '[0.6000000238418579|0.5]', '[0.6000000238418579|0.5]', '[0.75|0.5]', '[0.75|0.5]']
```

Auch die Gewichte eines Enums gehen mit und Panic:

```pycon
>>> text = '''(defenum Szene (Intro) (Drop) (Break))
... (Control szene :default (Intro))
... (Cues M (Cue 1 :set {szene (Drop)} :fade 0.1))
... (xfade (control szene) ((Drop) 1.0) (_ 0.0))
... ;; @ 2 (Go M)
... ;; @ 8 (Panic)
... ;; @ 12 (Panic)'''
>>> over_swaps(text, 10, 3, text) == over_swaps(text, 10, 5, text) == over_swaps(text, 10)
True
```

## Modell

```python
def written_now(islands, name):
    """(the list, its active cue) as the program has them now; None for what is not there."""
    tree, stand = list_named(islands, name), islands.desk.stands[name]
    return tree, next((cue for cue in cues_of(tree) if cue.key == stand.cue), None) if tree is not None else None
```
