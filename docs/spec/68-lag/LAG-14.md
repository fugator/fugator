---
type: rule
id: LAG-14
title: "Die Sprache zählt die ganze Zeit"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`lapse` in [[EVERY-07]] gibt die Zeit, die an einem Ort vergangen ist (`whole`); jede der genannten Formen liest sie"
---
# LAG-14 Die Sprache zählt die ganze Zeit

> Wo die Sprache selbst Zeit zählt, zählt sie die ganze Zeit seit dem vorigen gerechneten Tick, auch über `:max-dt` hinaus.

Satz Z1 ([[ADR-0181]], Karte 2: „A: Wo sie ohne den Hänger wäre“). Das tun:

- `playhead` ([[LINE-21]])
- `time-true`, `since-enter` und `state-time` ([[STATE-20]], [[STATE-22]], [[STATES-15]])
- `:after` in einem `states`, `wait`, `:timeout` und `stay … :for` ([[STATES-10]], [[STEP-09]], [[STEP-13]], [[STEP-15]])
- `:time` an einem `xfade` und `retain` ([[FADE-32]], [[FADE-43]], [[FADE-44]])
- `debounce`, `pulse-rate` und `time-scaled` ([[STATE-28]], [[STATE-34]], [[STATE-48]])
- das Alter in `delay` ([[NATIVE-07]])
- die Zeit hinter `:on` an `texture` und `audio` ([[FILE-17]])

Blenden von Cues zählen die Show-Zeit ([[CUE-24]]). Der Text jeder dieser Regeln nennt `tick-dt`; hier steht, was damit gemeint ist. Was ein Programm mit `tick-dt` und `tick-rate` selbst liest, bleibt begrenzt ([[ISLAND-28]]).

Gezeigt sind Sechzigstelsekunden. Der Rechner steht zwei Sekunden lang, und auf Tick 0 folgt Tick 121:

```fuga clean value=[1|1|0|0],[6|7|121|121],[1|8|122|122]
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(Timeline stueck)
(let [t (+ (prev t 0.0) (seconds tick-dt))]
  [(ticks tick-dt) (round-int (* 60.0 t)) (ticks (time-true true)) (ticks (playhead stueck))])
;; @ 2 :stands 2.0
```

```fuga finding=W-KOSTEN-02@2 value=[0|0|0],[121|242|121],[122|244|122]
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
[(ticks (since-enter)) (round-int (* 60.0 (seconds (time-scaled 2.0)))) (round-int (* 60.0 (seconds now)))]
;; @ 2 :stands 2.0
```

Eine Blende von vier Sekunden, die in Tick 1 beginnt, ist nach zwei Sekunden Stillstand um 121 Zweihundertvierzigstel weiter, und ebenso ein Element, das in Tick 1 verschwand:

```fuga clean value=240,239,118,117
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 2) (Hell) (Dunkel))]
  (round-int (* 240.0 (xfade l :time 4.0 ((Hell) 1.0) ((Dunkel) 0.0)))))
;; @ 4 :stands 2.0
```

```fuga clean value=[240|240],[240|239],[240|118],[240|117]
(let [t (+ (prev t 0) 1)
      xs (if (< t 2) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 4.0)]
    (round-int (* 240.0 r.weight))))
;; @ 4 :stands 2.0
```

Mit `:for 2.0` ist es danach weg, und auch die anderen kommen dort an, wo sie ohne den Hänger wären: `debounce` lässt den neuen Wert durch, `delay` gibt den, dessen Alter anderthalb Sekunden am nächsten kommt, und `pulse-rate` ist wahr, einmal für zwei versäumte Schläge:

```fuga clean value=2,2,1
(let [t (+ (prev t 0) 1)
      xs (if (< t 2) [1 2] [2])]
  (count (for-each [r (retain xs :key (fn [x] x) :for 2.0)] r.value)))
;; @ 4 :stands 2.0
```

```fuga clean value=[0|1|1],[0|1|0],[1|2|1],[1|2|0]
(let [t (+ (prev t 0) 1)]
  [(debounce (if (< t 2) 0 1) 1.0) (delay t 1.5) (if (pulse-rate 1.0) 1 0)])
;; @ 4 :stands 2.0
```

Ein Ton läuft weiter, wo er ohne den Hänger wäre:

```fuga finding=W-HINWEIS-20@3 value=Ton[],Ton[gong@0.0],Ton[gong@2.0166666507720947]
(Gpio knopf :pin 17)
(Sound gong :file "gong.wav")
(audio gong :on (port knopf pressed))
;; @ 0 gong (Sound :duration 5.0)
;; @ 1 knopf pressed
;; @ 4 :stands 2.0
```

Nicht dabei ist `smooth`: Er ist keine Uhr, er gleitet, und nach einer Lücke soll er weitergleiten und nicht springen. Hier geht er in einem `tick-dt` von 0,1 Sekunden 63 Hundertstel des Wegs:

```fuga clean value=0,632
(let [t (+ (prev t 0) 1)]
  (round-int (* 1000.0 (smooth (if (< t 2) 0.0 1.0) 0.1))))
;; @ 2 :stands 2.0
```

Im Körper eines `every-when` zählt beides die Ticks zusammen, in denen er nicht lief. Er läuft in den Ticks 0 und 122; dazwischen liegen Tick 1 und die Lücke:

```fuga clean value=[1|0],[1|0],[7|122]
(defop ticks [(d Duration)] -> Int (round-int (* 60.0 (seconds d))))
(let [t (+ (prev t 0) 1)]
  (every-when (= 1 (mod t 2)) [(ticks tick-dt) (ticks (since-enter))]))
;; @ 4 :stands 2.0
```

Das gilt auch ohne Rückstand, wo eine Periode länger ist als `:max-dt`: In einer Island mit 5 Hz ist `tick-dt` in jedem Tick auf 100 ms gekürzt ([[ISLAND-31]]), und `time-true` geht trotzdem richtig:

```pycon
>>> island_values('(defisland a :tick 5 [(seconds tick-dt) (round-int (* 5.0 (seconds (time-true true))))])', 'a', 4)
[(0.10000000149011612, 0), (0.10000000149011612, 1), (0.10000000149011612, 2), (0.10000000149011612, 3)]
```

Kommt in der Lücke ein Swap, zählt auch die neue Fassung ab dem letzten gerechneten Tick:

```fuga clean value=0,7,8
(round-int (* 60.0 (seconds (time-true true))))
;; @ 2 :stands 0.1
;; === swap 3
(+ 0 (round-int (* 60.0 (seconds (time-true true)))))
```

Auch eine Island mit `:resume true`, die ein Neustart weiterrechnen lässt, zählt von ihrem letzten Tick an ([[STORE-26]]). `a` steht hier bis genau zu ihm und rechnet dann ihren Tick 4:

```pycon
>>> [value for value, effects in run_session("""(defisland a :tick 60 :resume true :max-catchup 0 :out [(t Int :init 0)]
...   (send (round-int (* 60.0 (seconds (time-true true)))) -> t))
... (port a t)
... ;; @ 2 a :stands 0.05
... ;; === restart 4""", 7)]
[0, 0, 0, 0, 0, 4, 5]
```
