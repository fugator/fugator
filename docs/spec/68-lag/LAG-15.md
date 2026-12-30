---
type: rule
id: LAG-15
title: "Was erst beginnt"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`lapse` in [[EVERY-07]] mit `begins_now` aus [[ENTER-02]], und wo eine Form es selbst weiß, sie: `timed` in [[FADE-29]], `eval_retain` in [[FADE-43]], `eval_playhead` in [[95-timeline]], `leads` in [[94-states]]"
---
# LAG-15 Was erst beginnt

> Was in dem Tick nach einer Lücke erst beginnt, zählt in ihm höchstens eine Periode.

Satz Z2 ([[ADR-0181]], Karte 2: „A: Wo sie ohne den Hänger wäre“). Drückt jemand GO, während der Rechner hängt, liest es der erste Tick danach, und die Blende von zwei Sekunden dauert zwei Sekunden. Gezeigt sind Hundertzwanzigstel:

```fuga clean value=0,1,2,3
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 2) (Hell) (Dunkel))]
  (round-int (* 120.0 (xfade l :time 2.0 ((Hell) 0.0) ((Dunkel) 1.0)))))
;; @ 2 :stands 2.0
```

Lief davor schon eine andere Blende, ging sie in der Lücke weiter, und erst die letzte Periode gehört dem neuen Fall. Von `(A)` nach `(B)` geht es in Tick 1, und in Tick 122 kommt `(C)`: Die Gewichte sind dann 118, 120 und 1 von 239:

```fuga clean value=239,240,358
(defenum Z (A) (B) (C))
(let [t (+ (prev t 0) 1)
      z (if (= t 1) (A) (if (= t 2) (B) (C)))]
  (round-int (* 239.0 (xfade z :time 4.0 ((A) 1.0) ((B) 2.0) ((C) 0.0)))))
;; @ 4 :stands 2.0
```

Ebenso ein `retain` für ein Element, das erst in diesem Tick fehlt, und ein `wait`, der in ihm anfängt:

```fuga clean value=[240|240],[240|239],[240|238]
(let [t (+ (prev t 0) 1)
      xs (if (< t 2) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 4.0)]
    (round-int (* 240.0 r.weight))))
;; @ 2 :stands 2.0
```

```fuga clean effects=-,-,-,-,1->p,-
(let [t (+ (prev t 0) 1)]
  (sequence (wait-for (= t 2)) (wait 0.05) (send 1 -> p)))
;; @ 2 :stands 2.0
```

Ein `playhead`, der erst in diesem Tick läuft, geht eine Periode weit, und einer, der in ihm stehen bleibt, bleibt, wo er war:

```fuga clean value=[0|0],[1|0],[2|0]
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck)
(let [t (+ (prev t 0) 1)]
  [(ticks (playhead stueck :run (< 1 t))) (ticks (playhead stueck :run (< t 2)))])
;; @ 2 :stands 2.0
```

Ein Zweig, der in diesem Tick wieder zu rechnen beginnt, hatte bis dahin Pause und hat von der Lücke nichts gesehen:

```fuga clean value=0,-1,1,2
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck)
(let [t (+ (prev t 0) 1)]
  (if (= t 2) -1 (ticks (playhead stueck))))
;; @ 4 :stands 2.0
```

Und ein Zustand, in den ein `states` mit `back-to` zurückkehrt, zählt von dort weiter, wo er aufhörte. `(A)` galt zuletzt in Tick 0, zählt in Tick 123 ihren ersten Tick und ist nach sechs vorbei:

```fuga clean value=1,2,2,1,1,1,1,1,3
(defenum Z (A) (B) (C))
(let [t (+ (prev t 0) 1)]
  (match (states (A)
           ((A) (to (B) :when (= t 2)) (to (C) :after 0.1))
           ((B) (back-to (A) :when (= t 4))))
    ((A) 1) ((B) 2) ((C) 3)))
;; @ 6 :stands 2.0
```

Fallen die ersten Ticks einer Island aus, geht ihrem ersten gerechneten keine Lücke voraus, denn davor hat sie nichts gerechnet. Alles, was sie zählt, beginnt dann erst in ihm:

```fuga finding=W-KOSTEN-02@3 value=[6|0],[7|1],[8|2]
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck)
[(round-int (* 60.0 (seconds now))) (ticks (playhead stueck))]
;; @ 0 :stands 0.1
```
