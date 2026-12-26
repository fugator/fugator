---
type: rule
id: LINE-22
title: "Springen"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`eval_playhead` in [[95-timeline]]"
---
# LINE-22 Springen

> Ist der Wert hinter `:to` ein `(Some x)`, ist die Stelle in diesem Tick `x`, gleich was die anderen Sätze über den Kopf sagen.

T16 des Pakets ([[ADR-0145]], Karte 4). In Tick 2 springt er auf Tick 12 und läuft von dort weiter:

```fuga clean value=0,1,12,13,14
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(let [n (+ (prev n -1) 1)] (tick (playhead stueck :to (if (= n 2) (Some (seconds 0.2)) (None)))))
```

Auch im ersten Tick, und auch, wenn er steht:

```fuga clean value=30,30,6
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(let [n (+ (prev n -1) 1)]
  (tick (playhead stueck :run false :to (if (= n 0) (Some (seconds 0.5)) (if (= n 2) (Some (seconds 0.1)) (None))))))
```

Ein Kreis hält den Sprung nicht auf: Vom Kreis aus geht es genau auf sein Ende und von dort weiter, ohne Rücksprung. Gezeigt sind halbe Ticks; 0,125 Sekunden sind siebeneinhalb:

```fuga clean value=0,2,4,6,8,15,17
(Timeline stueck (Loop 0:00.05 0:00.125))
(let [n (+ (prev n -1) 1) k (playhead stueck :to (if (= n 5) (Some (seconds 0.125)) (None)))]
  (round-int (* 120.0 (seconds k))))
```

Eine Stelle vor 0 ist auch eine; dort gilt, was vor dem ersten `Key` gilt ([[LINE-11]]):

```fuga clean value=-6,-5
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(let [n (+ (prev n -1) 1)] (tick (playhead stueck :to (if (= n 0) (Some (- (seconds 0.0) (seconds 0.1))) (None)))))
```
