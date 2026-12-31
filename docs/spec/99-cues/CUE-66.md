---
type: rule
id: CUE-66
title: "Eine Blende, die unterwegs keinen Wert hat"
status: interpretation
source: "Auslegung von „steht ein Fader […] s Sekunden danach auf `(lerp a b (/ s t))`“ ([[CUE-24]]) nach dem Vorbild von [[CUE-62]] und [[FAIL-08]]"
implementation: "`on_its_way` in [[CUE-24]] bewegt den Fader dann nicht; `bring` in [[CUE-25]] lässt ihn dafür zuerst, wo er steht"
---
# CUE-66 Eine Blende, die unterwegs keinen Wert hat

> Hat das `lerp` einer Blende in einem Tick keinen Wert oder einen, der nicht endlich ist, bleibt der Fader in diesem Tick, wo er steht, und die Blende geht weiter.

Eine Auslegung. [[CUE-24]] sagt, wo der Fader in jedem Tick steht, und nicht, was gilt, wenn das `lerp` dort scheitert. [[CUE-62]] spricht vom Ziel, das ein Cue setzt, nicht vom Weg dorthin: „geschieht an diesem Fader nichts“. Ein Control ist ein Port von `show` ([[PORT-26]]), und einer, dem ein neuer Wert fehlt, behält seinen ([[FAIL-08]]).

Auf der Bühne trifft das nur ein `Lerp`, das das Programm selbst schreibt ([[IFACE-28]]), etwa für eine Lage im Raum, die unterwegs etwas ausweichen soll. Hier scheitert es auf halbem Weg. Die Lage bleibt so lange stehen, das Licht im selben Cue blendet ruhig weiter, und am Ende sind beide am Ziel:

```fuga clean value=[0.0|0.0],[0.125|0.125],[0.25|0.375],[0.25|0.625],[0.8749999403953552|0.8749999403953552],[1.0|1.0],[1.0|1.0]
(defrecord Lage (x Float))
(instance Lerp Lage
  (lerp [a b w]
    (if (and (> w 0.3) (< w 0.7)) (raise "zu nah") (Lage :x w))))
(Control lage :default (Lage :x 0.0))
(Control licht :default 0.0)
(Cues M (Cue 1 :set {lage (Lage :x 1.0) licht 1.0} :fade 0.06666667))
(let [l (control lage)] [l.x (control licht)])
;; @ 0 (Go M)
```

Ein Loch hat nie einen Wert ([[HOLE-01]]). Wer das `lerp` umschreibt, während die Blende läuft, hält die Lage also an, bis dort etwas steht, und dann ist sie, wo die Blende inzwischen ist:

```pycon
>>> text = '''(defrecord Lage (x Float))
... (instance Lerp Lage (lerp [a b w] (Lage :x w)))
... (Control lage :default (Lage :x 0.0))
... (Cues M (Cue 1 :set {lage (Lage :x 1.0)} :fade 0.1))
... (let [l (control lage)] l.x)
... ;; @ 0 (Go M)'''
>>> [round(v, 3) for v in over_swaps(text, 8, 3, text.replace('(Lage :x w)', '_'), 5, text)]
[0.0, 0.083, 0.25, 0.417, 0.417, 0.417, 0.917, 1.0]
```

Scheitert es schon im Tick des `Go`, steht der Fader dort noch, wo er vor dem Cue stand, und nicht am Ziel. Scheitert es immer, springt er am Ende der Zeit:

```fuga clean value=0.25,0.25,0.25,1.0,1.0,1.0,1.0
(defrecord Lage (x Float))
(instance Lerp Lage (lerp [a b w] (at! [a] 4)))
(Control lage :default (Lage :x 0.25))
(Cues M (Cue 1 :set {lage (Lage :x 1.0)} :fade 0.03333334))
(let [l (control lage)] l.x)
;; @ 0 (Go M)
```

Ist nur ein Feld nicht endlich, bleibt die Lage ganz stehen, wie bei einem Ziel, das nicht endlich ist ([[CUE-62]]):

```fuga clean value=[0.0|0.0],[0.125|0.125],[0.25|0.25],[0.25|0.25],[0.8749999403953552|0.8749999403953552],[1.0|1.0],[1.0|1.0]
(defrecord Lage (x Float) (y Float))
(instance Lerp Lage
  (lerp [a b w]
    (Lage :x (if (and (> w 0.3) (< w 0.7)) (/ 1.0 0.0) w) :y w)))
(Control lage :default (Lage :x 0.0 :y 0.0))
(Cues M (Cue 1 :set {lage (Lage :x 1.0 :y 1.0)} :fade 0.06666667))
(let [l (control lage)] [l.x l.y])
;; @ 0 (Go M)
```

Beginnt in einem solchen Tick ein neuer Cue, geht er dort los, wo der Fader steht ([[CUE-32]]):

```fuga clean value=0.0,0.125,0.25,0.3125,0.3125,0.4375,0.5
(defrecord Lage (x Float))
(instance Lerp Lage
  (lerp [a b w]
    (if (and (> w 0.3) (< w 0.7)) (raise "zu nah") (Lage :x (+ a.x (* w (- b.x a.x)))))))
(Control lage :default (Lage :x 0.0))
(Cues M (Cue 1 :set {lage (Lage :x 1.0)} :fade 0.06666667) (Cue 2 :set {lage (Lage :x 0.5)} :fade 0.06666667))
(let [l (control lage)] l.x)
;; @ 0 (Go M)
;; @ 3 (Go M)
```

`check` weist auf ein solches `lerp` nicht hin. Der Hinweis aus [[FAIL-37]] steht an einem Aufruf im Text, und hier ruft der Host.
