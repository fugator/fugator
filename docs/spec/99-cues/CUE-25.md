---
type: rule
id: CUE-25
title: "Ohne Blende"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-25 Ohne Blende

> Ohne `:fade`, mit `t` höchstens 0 und wo der Fader noch keinen Wert hat, steht er im Tick des `Go` auf `b`.

Satz N25 zu P1 ([[ADR-0170]]). Ohne `:fade`, mit `:fade 0.0` und mit einer Zeit unter 0:

```fuga clean value=0.0,0.0,0.25,0.5,0.75,0.75
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.25}) (Cue 2 :set {w 0.5} :fade 0.0) (Cue 3 :set {w 0.75} :fade -1.0))
(control w)
;; @ 2 (Go M)
;; @ 4 (Go M)
;; @ 6 (Go M)
```

Ein Control ohne `:default` hat vor der ersten Bewegung keinen Wert, von dem es losgehen könnte ([[SRC-09]]):

```fuga clean value=0.0,0.0,1.0,1.0
(Control w)
(Cues M (Cue 1 :set {w 1.0} :fade 2.0))
(control w :init 0.0)
;; @ 2 (Go M)
```

## Modell

```python
def bring(islands, name, k, goal, lasts):
    """A cue moves the fader of a control to a value in so many seconds, and not at all to None (CUE-62)."""
    if goal is None:
        return
    desk, start, way = islands.desk, fader_stands(islands, name, k), way_between(islands.trees, name)
    weights = desk.weights.get(name, {} if start is None or way != ENUM else {start.name: (start, 1.0)})
    glides = start is not None and way is not None and lasts > 0.0
    by_hand(islands, name, k, start if glides and way != ENUM else goal)
    if glides:
        desk.blends[name] = Blend(weights if way == ENUM else start, goal, k, lasts)
        on_its_way(islands, name, desk.blends[name], k)
```
