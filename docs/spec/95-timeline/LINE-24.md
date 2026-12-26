---
type: rule
id: LINE-24
title: "Aus dem Kreis"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`moved` in [[LINE-21]]"
---
# LINE-24 Aus dem Kreis

> War der Wert hinter `:leave` in einem Tick wahr, seit der Kopf in den `Loop` kam, an dessen Anfang zurücksprang oder durch `:to` dort steht, der Tick des Eintritts und der des Endes eingeschlossen, geht er am Ende weiter.

T18 des Pakets ([[ADR-0145]], Karte 5). Go kommt in Tick 4, und der Kopf läuft den Kreis zu Ende und dann weiter:

```fuga clean value=0,1,2,3,4,5,6,7
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck (Loop 0:00.05 0:00.1))
(let [n (+ (prev n -1) 1)] (tick (playhead stueck :leave (= n 4))))
```

Es zählt auch in dem Tick, in dem er in den Kreis kommt, und in dem, in dem er das Ende erreicht; einen Tick davor zählt es nicht:

```fuga clean value=[0|0|0],[1|1|1],[2|2|2],[3|3|3],[4|4|4],[5|5|5],[6|6|3],[7|7|4]
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck (Loop 0:00.05 0:00.1))
(let [n (+ (prev n -1) 1)]
  [(tick (playhead stueck :leave (= n 3))) (tick (playhead stueck :leave (= n 6))) (tick (playhead stueck :leave (= n 2)))])
```

Nach einem Rücksprung zählt nur ein neues Go. Hier kommt es in Tick 7, im zweiten Durchgang. Wer durch `:to` im Kreis steht, beginnt ebenso neu, auch wenn vorher Go kam:

```fuga clean value=[0|0],[1|1],[2|2],[3|3],[4|4],[5|4],[3|5],[4|3],[5|4],[6|5]
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck (Loop 0:00.05 0:00.1))
(let [n (+ (prev n -1) 1)]
  [(tick (playhead stueck :leave (= n 7)))
   (tick (playhead stueck :leave (= n 4) :to (if (= n 5) (Some (seconds 0.0667)) (None))))])
```

Mit einem Sprung und Go in demselben Tick geht er am Ende weiter, und an zwei Kreisen hintereinander braucht jeder sein Go; eines in dem Tick, in dem er vom ersten in den zweiten kommt, zählt für beide:

```fuga clean value=[4|0|0],[5|1|1],[6|2|2],[7|0|3],[8|1|4]
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline einer (Loop 0:00.05 0:00.1))
(Timeline zwei (Loop 0:00 0:00.05) (Loop 0:00.05 0:00.1))
(let [n (+ (prev n -1) 1)]
  [(tick (playhead einer :leave (= n 0) :to (if (= n 0) (Some (seconds 0.0667)) (None))))
   (tick (playhead zwei))
   (tick (playhead zwei :leave (= n 3)))])
```

Kommt Go nur im ersten Kreis, hält ihn der zweite fest:

```fuga clean value=0,1,2,3,4,5,3,4
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline zwei (Loop 0:00 0:00.05) (Loop 0:00.05 0:00.1))
(let [n (+ (prev n -1) 1)] (tick (playhead zwei :leave (= n 1))))
```

Kommt ein Kreis im laufenden Programm um den Kopf herum dazu, beginnt er dort neu, und ein Go von vorher zählt nicht:

```fuga clean value=0,1,2,3,4,5,0,1
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck)
(let [n (+ (prev n -1) 1)] (tick (playhead stueck :leave (= n 2))))
;; === swap 3
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck (Loop 0:00 0:00.1))
(let [n (+ (prev n -1) 1)] (tick (playhead stueck :leave (= n 2))))
```
