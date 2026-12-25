---
type: rule
id: CUE-52
title: "Ein Swap ändert den Stand"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-52 Ein Swap ändert den Stand

> Ändert ein Swap den Stand einer Liste an ihrem aktiven Cue, bewegt er jedes Control, dessen Wert darin neu ist, sich geändert hat oder fehlt, wie ein `Go`, in der Zeit hinter `:update-fade` an `Cues`.

Satz N52 zu F6 ([[ADR-0170]]). Auch Werte, die von einem Cue davor kommen, gehören zum Stand ([[CUE-20]]). Cue 2 steht; der Swap nach Tick 3 ändert `w` in Cue 1, nimmt `h` dazu und lässt `g` fallen. In 0.05 s ist alles da, `g` auf seinem `:default`:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Control h :default 0.0 :range [0 1])
... (Control g :default 0.25)
... (Cues M :update-fade 0.05 (Cue 1 :set {w 0.8}) (Cue 2 :set {g 1.0}))
... [(control w) (control h) (control g)]
... ;; @ 0 (Go M)
... ;; @ 2 (Go M)'''
>>> new = text.replace('w 0.8', 'w 0.5').replace('g 1.0', 'h 1.0')
>>> [str(v) for v in over_swaps(text, 9, 3, new)]
['[0.0|0.0|0.25]', '[0.800000011920929|0.0|0.25]', '[0.800000011920929|0.0|1.0]', '[0.800000011920929|0.0|1.0]', '[0.75|0.1666666716337204|0.875]', '[0.6499999761581421|0.5|0.625]', '[0.550000011920929|0.8333333730697632|0.3749999701976776]', '[0.5|1.0|0.25]', '[0.5|1.0|0.25]']
```

Auch wenn die Hand den Fader zuletzt hatte: Was zuletzt geschah, ist die Änderung. Was sie nicht ändert, bewegt sich nicht:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Control h :default 0.0 :range [0 1])
... (Cues M :update-fade 0.0 (Cue 1 :set {w 0.8 h 0.8}))
... [(control w) (control h)]
... ;; @ 0 (Go M)
... ;; @ 2 w 0.1
... ;; @ 2 h 0.1'''
>>> [str(v) for v in over_swaps(text, 5, 3, text.replace('w 0.8', 'w 0.5'))]
['[0.0|0.0]', '[0.800000011920929|0.800000011920929]', '[0.10000000149011612|0.10000000149011612]', '[0.10000000149011612|0.10000000149011612]', '[0.5|0.10000000149011612]']
```

Lässt ein Swap ein Control in einer Liste fallen und löscht er zugleich die andere, die es auch gesetzt hat, gilt der Stand danach: Keine Liste hat es mehr. Dasselbe, wenn beide es fallen lassen; ohne `:default` bleibt es dann stehen ([[CUE-22]]):

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Control h)
... (Cues A :update-fade 0.0 (Cue 1 :set {w 0.5 h 0.5}))
... (Cues B (Cue 1 :set {w 1.0 h 1.0}))
... [(control w) (control h :init 0.0)]
... ;; @ 0 (Go A)
... ;; @ 2 (Go B)'''
>>> [str(v) for v in over_swaps(text, 5, 3, text.replace('(Cues B (Cue 1 :set {w 1.0 h 1.0}))', '').replace('{w 0.5 h 0.5}', '{}'))]
['[0.0|0.0]', '[0.5|0.5]', '[1.0|1.0]', '[1.0|1.0]', '[0.0|1.0]']
>>> [str(v) for v in over_swaps(text, 5, 3, text.replace('{w 1.0 h 1.0}', '{}').replace('{w 0.5 h 0.5}', '{}').replace('Cues B', 'Cues B :update-fade 0.0'))]
['[0.0|0.0]', '[0.5|0.5]', '[1.0|1.0]', '[1.0|1.0]', '[0.0|1.0]']
```

Ändert er dasselbe Control in zwei Listen, gilt die, die zuletzt ein `Go` bekam, wie in [[CUE-22]]:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (Cues A :update-fade 0.0 (Cue 1 :set {w 0.5}))
... (Cues B :update-fade 0.0 (Cue 1 :set {w 1.0}))
... (control w)
... ;; @ 0 (Go A)
... ;; @ 2 (Go B)'''
>>> new = text.replace('w 0.5', 'w 0.25').replace('w 1.0', 'w 0.75')
>>> over_swaps(text, 5, 3, new), over_swaps(text.replace('(Go A)', '(Go C)').replace('(Go B)', '(Go A)').replace('(Go C)', '(Go B)'), 5, 3, new)
([0.0, 0.5, 1.0, 1.0, 0.75], [0.0, 1.0, 0.5, 0.5, 0.25])
```

## Modell

```python
def stands_anew(islands, k):
    """Each list whose active cue is still there (CUE-54) moves what changed in its Stand, which is something only in the first tick
    of show after a swap."""
    stands = islands.desk.stands
    before, there = dict(stands), {name: written_now(islands, name) for name in stands}
    there = {name: (tree, cue) for name, (tree, cue) in there.items() if cue is not None}
    stands.update({name: stand_at(islands, tree, cue, k) for name, (tree, cue) in there.items()})
    for name, (tree, cue) in there.items():
        old = before[name]
        goals = {c: v for c, (by, v) in stands[name].values.items() if c not in old.values or not same_value(old.values[c][1], v)}
        for c, value in {**goals, **let_go(islands, name, old, k)}.items():
            bring(islands, c, k, value, update_seconds(islands, tree, k))
```
