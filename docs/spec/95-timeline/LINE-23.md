---
type: rule
id: LINE-23
title: "Im Kreis"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`moved` in [[LINE-21]]"
---
# LINE-23 Im Kreis

> Käme der Kopf aus einem `Loop` über dessen Ende, steht er stattdessen um so viel hinter dessen Anfang, wie er über das Ende hinaus wäre.

T17 des Pakets ([[ADR-0145]], Karte 5: „A: Der Kreis steht auf der Timeline“). Von Tick 3 bis vor Tick 6 im Kreis:

```fuga clean value=0,1,2,3,4,5,3,4,5,3
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck (Loop 0:00.05 0:00.1))
(tick (playhead stueck))
```

Der Rest geht nicht verloren: Dieser Kreis ist 4,5 Ticks lang und kommt nach neun Ticks wieder genau hin.

```fuga clean value=0.0,1.0,2.0,3.0,4.0,0.5,1.5,2.5,3.5,0.0
(Timeline stueck (Loop 0.0 0.075))
(let [k (playhead stueck)] (/ (float (round-int (* 120.0 (seconds k)))) 2.0))
```

Nur wer aus dem Kreis kommt, springt zurück; wer über ihn hinweg springt oder erst hinter ihm beginnt, läuft weiter ([[LINE-22]]). Ein Kreis, der kürzer ist als ein Tick, hält den Kopf darum nicht: Er käme mit dem Rest schon wieder über das Ende hinaus.

```fuga clean value=0,1,2,3
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck (Loop 0:00.02 0:00.03))
(tick (playhead stueck))
```
