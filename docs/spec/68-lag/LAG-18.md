---
type: rule
id: LAG-18
title: "Im Kreis über eine Lücke"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`through` in [[95-timeline]]"
---
# LAG-18 Im Kreis über eine Lücke

> Über eine Lücke läuft ein Kopf in einem `Loop` so oft um, wie die Zeit reicht.

Satz Z5 ([[ADR-0181]], Karte 2: „A: Wo sie ohne den Hänger wäre“). Der Kreis geht von 1,0 bis 1,5 Sekunden, der Kopf steht vor dem Hänger bei 1,2, das sind 72 Ticks. Danach steht er bei 73 und nicht bei 193 hinter dem Kreis:

```fuga clean value=72,73,74
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck (Loop 0:01 0:01.5))
(let [t (+ (prev t 0) 1)]
  (ticks (playhead stueck :to (if (= t 1) (Some (seconds 1.2)) (None)))))
;; @ 2 :stands 2.0
```

Auch in einen Kreis, der auf dem Weg liegt, geht er und bleibt darin:

```fuga clean value=0,61,62
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck (Loop 0:01 0:01.5))
(ticks (playhead stueck))
;; @ 2 :stands 2.0
```

Kam vor der Lücke ein Go, verlässt er den Kreis am Ende ([[LINE-24]]), und im nächsten bleibt er wieder:

```fuga clean value=[72|72],[193|133],[194|134]
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline allein (Loop 0:01 0:01.5))
(Timeline zwei (Loop 0:02 0:02.5) (Loop 0:01 0:01.5))
(let [t   (+ (prev t 0) 1)
      hin (if (= t 1) (Some (seconds 1.2)) (None))]
  [(ticks (playhead allein :to hin :leave (= t 1))) (ticks (playhead zwei :to hin :leave (= t 1)))])
;; @ 2 :stands 2.0
```

Das gilt auch, wenn der nächste gleich dort beginnt:

```fuga clean value=72,109,110
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck (Loop 0:01 0:01.5) (Loop 0:01.5 0:02.2))
(let [t (+ (prev t 0) 1)]
  (ticks (playhead stueck :to (if (= t 1) (Some (seconds 1.2)) (None)) :leave (= t 1))))
;; @ 2 :stands 2.0
```

Endet die Lücke im selben Kreis, gilt ein Go von vorher noch. Beide Köpfe stehen hier bei 3, am Anfang des Kreises; der erste geht an seinem Ende weiter, der zweite nicht. Nach dem Umlauf in einer längeren Lücke hält der Kreis ihn wie zuvor:

```fuga clean value=[3|3],[7|7],[8|8],[9|3],[10|4]
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck (Loop 0:00.05 0:00.15))
(let [t   (+ (prev t 0) 1)
      hin (if (= t 1) (Some (seconds 0.05)) (None))]
  [(ticks (playhead stueck :to hin :leave (= t 1))) (ticks (playhead stueck :to hin))])
;; @ 2 :stands 0.05
```

```fuga clean value=3,4,5,6,7,8,3
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck (Loop 0:00.05 0:00.15))
(let [t (+ (prev t 0) 1)]
  (ticks (playhead stueck :to (if (= t 1) (Some (seconds 0.05)) (None)))))
;; @ 2 :stands 0.1
```

Kreise, die hinter dem Kopf liegen oder die er noch nicht erreicht, halten ihn nicht:

```fuga clean value=120,241,242
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck (Loop 0:01 0:01.5) (Loop 0:05 0:06))
(let [t (+ (prev t 0) 1)]
  (ticks (playhead stueck :to (if (= t 1) (Some (seconds 2.0)) (None)))))
;; @ 2 :stands 2.0
```

Ist `:leave` im letzten Tick vor der Lücke wahr und im ersten danach noch, war es auch dazwischen wahr, und der Kopf geht aus jedem Kreis am Ende weiter. Der Techniker hat die Kreise hier abgeschaltet; nach drei Sekunden steht der Kopf dahinter und nicht bei 61:

```fuga clean value=[0|0],[181|61],[182|62]
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck (Loop 0:01 0:01.5))
(let [t (+ (prev t 0) 1)]
  [(ticks (playhead stueck :leave true)) (ticks (playhead stueck :leave (= t 1)))])
;; @ 2 :stands 3.0
```

Ein Go, das der erste Tick danach liest, gilt ab diesem Tick; wann es in der Lücke kam, weiß niemand. Der Kreis geht hier von Tick 3 bis Tick 9; nach dem Hänger steht der Kopf bei 7:

```fuga clean value=[0|0],[7|7],[8|8],[9|3],[10|4]
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck (Loop 0:00.05 0:00.15))
(let [t (+ (prev t 0) 1)]
  [(ticks (playhead stueck :leave (= t 2))) (ticks (playhead stueck))])
;; @ 2 :stands 0.1
```

[[LINE-23]] rechnet nur einen Umlauf und lässt den Kopf aus einem Kreis, der kürzer ist als ein Tick; das bleibt für einen Kreis, der kürzer ist als eine Periode:

```fuga clean value=0,121,122
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck (Loop 0:00.02 0:00.03))
(ticks (playhead stueck))
;; @ 2 :stands 2.0
```
