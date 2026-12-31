---
type: rule
id: LAG-05
title: "Was ein ausgefallener Tick tut"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`arrival` der `Islands` in [[61-ports]] stellt zu; einen ausgefallenen Tick überspringt `next_instant` dort"
---
# LAG-05 Was ein ausgefallener Tick tut

> Ein ausgefallener Tick rechnet nichts, ändert keine Zelle und sendet nichts; was ihm zugestellt wäre, liest der nächste Tick, den die Island rechnet.

Satz R5 ([[ADR-0181]]). Der zweite Halbsatz folgt aus [[ISLAND-03]] („der erste Tick des Empfängers nach ihrer Sendezeit, der noch nicht gerechnet ist“) und aus 6.6 Punkt 3. Drückt jemand während des Hängers dreimal eine Taste, liest der nächste Tick drei Events. `main` rechnet hier Tick 0 und dann Tick 7:

```fuga finding=W-HINWEIS-20@3 value=0,3,3
(use core input)
(Gpio knopf :pin 17)
(let [n (+ (prev n 0) (count (port knopf pressed)))] n)
;; @ 2 :stands 0.1
;; @ 4 knopf pressed
;; @ 6 knopf pressed
;; @ 8 knopf pressed
```

Ein Wert-Port liest den neuesten Wert, einer mit `:all` alle, die seit dem vorigen gerechneten Tick kamen:

```fuga clean value=[0|0],[7|7],[8|1]
(defisland welt :tick 60 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
[(port welt n) (count (port welt n :read :all))]
;; @ 2 main :stands 0.1
```

Was ein ausgefallener Tick gesendet hätte, kommt nie an. `welt` lässt hier die Ticks 2 bis 13 aus, und ihr Zähler geht danach weiter, als hätte es sie nicht gegeben:

```pycon
>>> text = """(defisland welt :tick 120 :max-catchup 0 :out [(n Int :init 0)]
...   (let [n (+ (prev n 0) 1)] (send n -> n)))
... (port welt n)
... ;; @ 2 welt :stands 0.1"""
>>> island_values(text, 'main', 10)
[0, 2, 2, 2, 2, 2, 2, 2, 4, 6]
```
