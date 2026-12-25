---
type: rule
id: SWAP-68
title: "Ein Swap, der den Schutz einschaltet"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`cells_swapped` in [[98-finite]]"
---
# SWAP-68 Ein Swap, der den Schutz einschaltet

> Nimmt ein Swap `:nan-guard false` weg, zählt jeder Teil einer Zelle, der nicht endlich ist, als nie angenommen.

Satz N15 zu W8 ([[ADR-0162]]). `x` ist Unendlich und käme aus der Zelle nie mehr heraus, denn jeder neue Wert wäre wieder Unendlich, und die Zelle behielte ihren alten ([[FINITE-05]]). Ab dem Swap beginnt sie mit ihrem Startwert wie bei einem frischen Start der neuen Fassung ([[FINITE-12]]); eine Bestätigung braucht es nicht:

```fuga clean value=0.0,0.0,0.0,1.0,2.0
(defisland a :tick 60 :nan-guard false :out [(n Float :init 0.0)]
  (let [x (+ (prev x 0.0) (/ 1.0 0.0))] (send x -> n)))
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [x (+ (prev x 0.0) 1.0)] (send x -> n)))
(port a n)
```

Was in der Zelle endlich ist, bleibt; hier zählt das zweite Element weiter:

```fuga clean value=[0.0],[0.0],[0.0|2.0],[1.0|3.0],[2.0|4.0]
(defisland a :tick 60 :nan-guard false :out [(ns (List Float) :init [0.0])]
  (let [t (+ (prev t 0) 1)
        xs (for-each [x (prev xs [0.0 0.0]) :index i] (if (= i 0) (/ 1.0 0.0) (+ x 1.0)))]
    (if (= t 2) (send [0.0 2.0] -> ns) (nothing))))
(port a ns)
;; === swap 2
(defisland a :tick 60 :out [(ns (List Float) :init [0.0])]
  (let [t (+ (prev t 0) 1)
        xs (for-each [x (prev xs [0.0 0.0]) :index i] (+ x 1.0))]
    (send xs -> ns)))
(port a ns)
```

Was nie angenommen ist, kommt auch nicht wieder, wenn ein späterer Swap den Schutz von neuem abschaltet. Das `every-when` läuft nur im ersten Tick; vom Swap an ist das zweite Element 0.0 ([[FINITE-14]]), auch in der dritten Fassung, und beide sind unter 9:

```fuga clean value=0,1,1,2,2,2,2
(defisland a :tick 60 :nan-guard false :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1) xs (every-when (= t 1) [1.0 (/ 1.0 0.0)])] (send (count (filter xs (fn [x] (< x 9.0)))) -> n)))
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1) xs (every-when (= t 1) [1.0 (/ 1.0 0.0)])] (send (count (filter xs (fn [x] (< x 9.0)))) -> n)))
(port a n)
;; === swap 4
(defisland a :tick 60 :nan-guard false :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1) xs (every-when (= t 1) [1.0 (/ 1.0 0.0)])] (send (count (filter xs (fn [x] (< x 9.0)))) -> n)))
(port a n)
```

Das gilt für alles, was etwas in den nächsten Tick trägt, auch für die Fälle, die ein `xfade` mit `:time` ausblendet. Bis zum Swap ist `c` NaN, und der Fall gibt 2.0; danach blendet er mit dem neutralen Wert aus und gibt 1.0 wie der andere:

```fuga clean value=0.0,2.0,2.0,1.0,1.0
(defenum Licht (Farbe Float) (Schwarz))
(defisland a :tick 60 :nan-guard false :out [(n Float :init 0.0)]
  (let [t (+ (prev t 0) 1)
        m (if (< t 3) (Farbe (/ 0.0 0.0)) (Schwarz))]
    (send (xfade m :time 1.0 ((Farbe c) (if (finite? c) 1.0 2.0)) ((Schwarz) 1.0)) -> n)))
(port a n)
;; === swap 2
(defenum Licht (Farbe Float) (Schwarz))
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [t (+ (prev t 0) 1)
        m (if (< t 3) (Farbe (/ 0.0 0.0)) (Schwarz))]
    (send (xfade m :time 1.0 ((Farbe c) (if (finite? c) 1.0 2.0)) ((Schwarz) 1.0)) -> n)))
(port a n)
```

Ein Event, dem beim Swap ein Teil genommen wird, hält `gather` nicht mehr ([[STATE-47]]), auch wenn es erst in der dritten Fassung wieder läuft; eine 0.0 wäre ein Event, das es nie gab:

```fuga clean value=[0.0],[],[0.0],[],[3.0],[3.0|4.0]
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(defisland a :tick 60 :nan-guard false :out [(ns (List Float) :init [0.0])]
  (let [t (+ (prev t 0) 1)
        werte (for-each [e (port ohr beat)] (if (= e 1) (/ 1.0 0.0) (float e)))]
    (send (if (= t 3) (list Float) (for-each [x (gather false werte)] x)) -> ns)))
(port a ns)
;; === swap 2
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(defisland a :tick 60 :out [(ns (List Float) :init [0.0])]
  (let [t (+ (prev t 0) 1)
        werte (for-each [e (port ohr beat)] (if (= e 1) (/ 1.0 0.0) (float e)))]
    (send (if (= t 3) (list Float) (for-each [x (gather false werte)] x)) -> ns)))
(port a ns)
;; === swap 3
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(defisland a :tick 60 :nan-guard false :out [(ns (List Float) :init [0.0])]
  (let [t (+ (prev t 0) 1)
        werte (for-each [e (port ohr beat)] (if (= e 1) (/ 1.0 0.0) (float e)))]
    (send (if (= t 3) (list Float) (for-each [x (gather false werte)] x)) -> ns)))
(port a ns)
```
