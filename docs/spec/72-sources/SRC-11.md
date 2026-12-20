---
type: rule
id: SRC-11
title: "show sendet nichts außerhalb von :range"
status: decided
decisions:
  - "[[ADR-0090]]"
---
# SRC-11 `show` sendet nichts außerhalb von `:range`

> `show` sendet von einem Control mit `:range [lo hi]` keinen Wert unter `lo` oder über `hi`; steht sein Fader darunter oder darüber, gilt die Grenze als Wert des Faders.

Aus P4 ([[ADR-0090]]), als Satz N11, mit NG: „Eine Quelle liefert einen gültigen Wert … in ihrer deklarierten Größe“. Der `:default` liegt im Bereich ([[SRC-12]]); also liest kein Leser einen Wert außerhalb.

Der Fader geht in Tick 1 von `show` auf 1.5, darüber; `licht` liest die Grenze. Mit -0.5 liest es die untere:

```pycon
>>> text = '''(Control hell :default 0.5 :range [0 1])
... (defisland licht :tick 120 (control hell))
... ;; @ 1 hell 1.5'''
>>> island_values(text, 'licht', 4)
[0.5, 0.5, 1.0, 1.0]
>>> island_values(text.replace('1.5', '-0.5'), 'licht', 4)
[0.5, 0.5, 0.0, 0.0]
```

```fuga clean value=0.5,1.0,1.0
(Control hell :default 0.5 :range [0 1])
(control hell)
;; @ 1 hell 1.5
```

Ein Fader im Bereich gilt, wie er steht:

```fuga clean value=0.5,0.25,0.25
(Control hell :default 0.5 :range [0 1])
(control hell)
;; @ 1 hell 0.25
```

## Modell

```python
def clamped(f, lo, hi):
    """The value of a fader under :range [lo hi]: a fader below or above stands on the bound."""
    return lo if f < lo else hi if f > hi else f
```
