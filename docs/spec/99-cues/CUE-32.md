---
type: rule
id: CUE-32
title: "Go in einer Blende"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`bring` in [[CUE-25]] und `by_hand` in [[99-cues]] ersetzen nur die Blende des Controls, das sie bewegen, und beginnen bei `fader_stands`"
---
# CUE-32 Go in einer Blende

> Bewegt etwas ein Control in seiner Blende, endet sie, und das Neue beginnt, wo der Fader steht; jedes andere Control blendet zu Ende.

Satz N32 zu F8 ([[ADR-0170]]). Cue 1 bringt `w` und `h` in 0.2 s auf 1.0; bei `k` = 12 kommt Cue 2 und nimmt nur `h` mit zurück, in 0.05 s. `w` läuft in seiner alten Zeit weiter:

```fuga clean value=[0.0|0.0],[0.0416666679084301|0.0416666679084301],[0.125|0.125],[0.2083333432674408|0.2083333432674408],[0.2916666567325592|0.2916666567325592],[0.375|0.375],[0.4583333432674408|0.4583333432674408],[0.5416666865348816|0.4166666567325592],[0.625|0.25],[0.7083333134651184|0.08333331346511841],[0.7916666269302368|0.0],[0.875|0.0],[0.9583333134651184|0.0],[1.0|0.0],[1.0|0.0]
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 1.0 h 1.0} :fade 0.2) (Cue 2 :set {h 0.0} :fade 0.05))
[(control w) (control h)]
;; @ 0 (Go M)
;; @ 12 (Go M)
```

Zwei Drucke in einem Tick: Der zweite Cue beginnt, wo der Fader steht, und das ist nicht das Ziel des ersten.

```fuga clean value=0.0,0.0,0.0416666679084301,0.125,0.2083333432674408,0.2916666567325592,0.375,0.4583333432674408,0.5,0.5
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 1.0} :fade 0.1) (Cue 2 :set {w 0.5} :fade 0.1))
(control w)
;; @ 2 (Go M)
;; @ 2 (Go M)
```

Auch eine Hand beendet sie ([[CUE-23]]), hier bei `k` = 8:

```fuga clean value=0.0,0.0,0.0,0.06666667014360428,0.20000000298023224,0.5,0.5
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.0}) (Cue 2 :set {w 0.8} :fade 0.1))
(control w)
;; @ 0 (Go M)
;; @ 4 (Go M)
;; @ 8 w 0.5
```
