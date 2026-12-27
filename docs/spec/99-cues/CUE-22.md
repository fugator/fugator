---
type: rule
id: CUE-22
title: "Zurück vor den Cue, der es setzt"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-22 Zurück vor den Cue, der es setzt

> Fehlt im Stand am neuen Cue ein Control, das im Stand davor war, bewegt das `Go` es auf den Wert, den es im Stand einer anderen Liste hat, bei mehreren der, die zuletzt ein `Go` bekam, sonst auf seinen `:default`, und ohne einen bleibt es stehen.

Satz N22 zu P4 und W1 ([[ADR-0170]]). Cue 2 setzt `w`, Cue 1 nicht; zurück bei Cue 1 steht es wieder auf seinem `:default`:

```fuga clean value=[0.5|0.0],[0.5|0.25],[0.75|0.25],[0.5|0.25],[0.5|0.25]
(Control w :default 0.5 :range [0 1])
(Control h :default 0.0)
(Cues M (Cue 1 :set {h 0.25}) (Cue 2 :set {w 0.75}))
[(control w) (control h)]
;; @ 0 (Go M)
;; @ 2 (Go M)
;; @ 4 (Go M :cue 1)
```

Hat eine andere Liste es gesetzt, gilt deren Wert, und bei zweien der, die zuletzt ein `Go` bekam, hier erst `L` und dann `K`. Ein `Go` nach dem letzten Cue tut auch hier nichts ([[CUE-17]]):

```fuga clean value=0.0,0.5,1.0,0.5,1.0,0.5,0.25,0.25
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Cues L (Cue 1 :set {w 1.0}) (Cue 2 :set {h 0.5}))
(Cues K (Cue 1 :set {w 0.25}))
(Cues M (Cue 1 :set {h 0.0}) (Cue 2 :set {w 0.5}))
(control w)
;; @ 0 (Go K)
;; @ 0 (Go L)
;; @ 0 (Go M :cue 2)
;; @ 2 (Go M :cue 1)
;; @ 4 (Go K)
;; @ 4 (Go M :cue 2)
;; @ 6 (Go M :cue 1)
;; @ 8 (Go K :cue 1)
;; @ 8 (Go M :cue 2)
;; @ 10 (Go M :cue 1)
```

Ist der `:default` nicht endlich, gilt der neutrale Wert ([[FINITE-18]]), beim `Go` dorthin wie am Anfang einer Blende:

```fuga clean value=0.0,0.0833333358168602,0.25,0.4166666865348816,0.5,0.5,0.0,0.0
(Control w :default (/ 0.0 0.0))
(Cues M (Cue 1) (Cue 2 :set {w 0.5} :fade 0.05))
(control w)
;; @ 0 (Go M :cue 2)
;; @ 10 (Go M :cue 1)
```

Ohne `:default` bleibt es stehen, wo es ist:

```fuga clean value=0.0,0.5,0.5,0.5
(Control w)
(Control h :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {h 0.0}) (Cue 2 :set {w 0.5}))
(control w :init 0.0)
;; @ 0 (Go M :cue 2)
;; @ 2 (Go M :cue 1)
```

## Modell

```python
def let_go(islands, name, before, k):
    """{control: its goal} for each control that the Stand of this list had before and has no more; one without a goal stays,
    or with None for it (CUE-62)."""
    now, others, goals = islands.desk.stands[name], [stand for other, stand in islands.desk.stands.items() if other != name], {}
    for c in [c for c in before.values if c not in now.values and c in control_names(islands)]:
        held = [stand.values[c][1] for stand in others if c in stand.values]
        default = option(read_parts(declared_control(islands, c), 1)[1], ':default')
        if held or default is not None:
            value = held[-1] if held else host_value(islands, default, k)
            goals[c] = value if held else None if isinstance(value, NoValue) else as_start(value)
    return goals
```
