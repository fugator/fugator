---
type: rule
id: LINE-32
title: "Module"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-32 Module

> `Timeline`, `track`, `playhead` und `passed?` liegen in `media`.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2), bei `Video` und `texture` ([[FILE-93]]). `Track`, `Key`, `Clip`, `Loop` und `Marker` heißen in einer `Timeline` etwas und tragen dort keinen Vorsatz; außerhalb ist `Clip` ein Record der Bibliothek ([[SCORE-03]]) und liegt in `time` ([[SCORE-40]]).

```fuga clean value=0.5
(use media :as m)
(m/Timeline stueck (Track wind (Key 0:00 0.5)))
(m/track stueck.wind (m/playhead stueck))
```

```fuga finding=E-NAME-07@3
(use time :as t)
(Timeline stueck)
(seconds (t/playhead stueck))
```

Ein Programm darf eigene Namen so nennen ([[DEFOP-08]]):

```fuga clean value=3.0
(defop track [(x Float)] -> Float (* 2.0 x))
(defrecord Key (n Int))
(let [k (Key :n 1)] (+ (track 1.0) (float k.n)))
```

## Modell

```python
LIBRARY_MODULES['media'].update({'Timeline', 'track', 'playhead', 'passed?'})
```
