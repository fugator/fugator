---
type: rule
id: CUE-64
title: "Ein Send ohne Wert"
status: proposed
decisions:
  - "[[ADR-0177]]"
implementation: "`do_action` in [[99-cues]] und `compute` in [[61-ports]]; den Hinweis gibt [[FAIL-37]] mit `desk_kept` in [[99-cues]]"
---
# CUE-64 Ein Send ohne Wert

> Hat der Ausdruck in einem `Send` keinen Wert, schickt die Aktion nichts.

Satz N3 ([[ADR-0177]]), die Antwort auf [[NR-238]], wie bei `send` ([[FAIL-08]]). Die Aktion daneben geschieht:

```fuga finding=W-HINWEIS-30@3 value=0.0,0.75,0.75
(defisland a :tick 120 :in [(x Float :init 0.25) (y Float :init 0.25)] :out [(n Float :init 0.0)]
  (send (+ x y) -> n))
(Cues M (Cue 1 :do [(Send a x (at! [1.0] 4)) (Send a y 0.5)]))
(port a n)
;; @ 0 (Go M)
```

Der Hinweis nennt, was ausbliebe: an einem Gerät dessen Namen und an einem Wert in einem Cue das Control:

```pycon
>>> p = '''(Control w :default 0.0)
... (OscOut saal :address "10.0.0.5" :port 9000)
... (Cues M (Cue 1 :set {w (at! [1.0] 4)}
...   :do [(Send saal (at! [(osc "/los")] 4))]))'''
>>> [f.text for f in fails_unseen(gather(read(p)))]
['hier kann etwas scheitern (at! in Zeile 3); dann bleibt ohne neuen Wert: der Port w', 'hier kann etwas scheitern (at! in Zeile 4); dann bleibt ohne neuen Wert: die Wirkung an saal']
```

Für eine Zahl, die nicht endlich ist, gilt, was für `send` gilt: Ein Wert-Port nimmt sie nicht an ([[PORT-53]]), an einen Event-Port geht sie nicht ([[PORT-55]]), und was ein Gerät damit macht, sagen [[DEVICE-97]] bis [[DEVICE-99]]. Von der Liste, die Cue 2 schickt, kommt also an, was endlich ist, und das andere Element bleibt, wie es zuletzt ankam:

```fuga clean value=[0.25|0.25],[0.5|0.5],[0.75|0.5],[0.75|0.5]
(defisland a :tick 120 :in [(x (List Float) :init [0.25 0.25])] :out [(v (List Float) :init [0.25 0.25])]
  (send x -> v))
(Cues M (Cue 1 :do [(Send a x [0.5 0.5])]) (Cue 2 :do [(Send a x [0.75 (/ 1.0 0.0)])]))
(port a v)
;; @ 0 (Go M)
;; @ 2 (Go M)
```

Ein Schlag mit der Stärke NaN ist keiner:

```fuga clean value=0,1,1,1
(defisland a :tick 120 :in [(schlag (Events Float))] :out [(n Int :init 0)]
  (let [n (+ (prev n 0) (count schlag))] (send n -> n)))
(Cues M (Cue 1 :do [(Send a schlag 1.0) (Send a schlag (/ 0.0 0.0))]))
(port a n)
;; @ 0 (Go M)
```
