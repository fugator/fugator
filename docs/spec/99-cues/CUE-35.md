---
type: rule
id: CUE-35
title: "Was hinter :then steht"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-35 Was hinter :then steht

> Die Aktionen hinter `:then` geschehen, sobald seit dem `Go` die Zeit hinter `:fade` um ist, und ohne `:fade` im Tick des `Go`.

Satz N35 zu F4 und P6 ([[ADR-0170]]). Die Blende beginnt bei `k` = 2 und dauert zwölf Ticks von `show`; `Clear` geht bei `k` = 14 hinaus:

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.0833333358168602|0.0],[0.25|0.0],[0.4166666865348816|0.0],[0.5833333134651184|0.0],[0.75|0.0],[0.9166666865348816|0.0],[1.0|1.0],[1.0|1.0]
(Control w :default 0.0 :range [0 1])
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M (Cue 1 :set {w 1.0} :fade 0.1 :then [(Send welt cmd (Clear))]))
[(control w) (port welt n)]
;; @ 2 (Go M)
```

Ohne `:fade` geschieht es gleich, und auch ein Cue ohne Werte hat eine Zeit:

```fuga clean value=0.0,0.0,1.0,1.0,1.0,1.0,1.0
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M
  (Cue 1 :then [(Send welt cmd (Clear))])
  (Cue 2 :fade 0.05 :then [(Send welt cmd (Clear))]))
(port welt n)
;; @ 2 (Go M)
;; @ 6 (Go M)
```

Es zählt die Uhr des Cues und nicht der Fader: Greift eine Hand ein, kommt es trotzdem zur selben Zeit.

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.0833333358168602|0.0],[0.25|0.0],[0.0|0.0],[0.0|0.0],[0.0|0.0],[0.0|0.0],[0.0|1.0],[0.0|1.0]
(Control w :default 0.0 :range [0 1])
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M (Cue 1 :set {w 1.0} :fade 0.1 :then [(Send welt cmd (Clear))]))
[(control w) (port welt n)]
;; @ 2 (Go M)
;; @ 6 w 0.0
```

## Modell

```python
def sent_after(islands, k):
    """What the actions send whose time is over in this tick."""
    sent = []
    for name, waits in list(islands.desk.waiting.items()):
        if seconds_since(k, waits.since) >= waits.lasts:
            del islands.desk.waiting[name]
            for action in still_there(islands, name, waits):
                sent += do_action(islands, action, k)
    return sent
```
