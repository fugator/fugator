---
type: rule
id: FINITE-28
title: "Ein Zustand mit etwas darin, das nie endlich war"
status: interpretation
source: "Auslegung von FINITE-13 und FINITE-14 (ADR-0162) für das `states` aus ADR-0145, wie STEP-60 für einen Namen im Ablauf"
implementation: "`Tick.value` in [[94-states]]"
---
# FINITE-28 Ein Zustand mit etwas darin, das nie endlich war

> Wechselt ein `states` in einen Zustand, in dem ein Teil nicht endlich ist und für den es keinen alten Wert hat, gibt es vom nächsten Tick an dort den neutralen Wert seines Typs.

Der Zustand eines `states` ist eine Zelle ([[STATES-05]]), und für ihren alten Wert gilt [[FINITE-11]]: derselbe Fall des Enums. Hat sie keinen, liest ein `prev` den Teil aus seinem Startwert ([[FINITE-13]]). Ein `states` rechnet `start` nur in seinem ersten Tick, und darum bleibt nur der neutrale Wert ([[FINITE-14]]), wie bei einem Namen im Ablauf ([[STEP-60]]). Im Tick des Wechsels gilt das Ziel, wie es gerechnet ist:

```fuga clean value=-1.0,inf,0.0,0.0
(defenum Z (Zu) (Auf Float))
(match (states (Zu) ((Zu) (to (Auf (/ 1.0 0.0)) :after 0.0)) ((Auf _) (to (Zu) :when false)))
  ((Zu) -1.0) ((Auf x) x))
```

Auch wenn `start` derselbe Fall ist:

```fuga clean value=3.0,-1.0,NaN,0.0,0.0
(defenum Z (Zu) (Auf Float))
(let [t (+ (prev t 0) 1)]
  (match (states (Auf 3.0)
           ((Auf _) (to (Zu) :when (= t 2)))
           ((Zu) (to (Auf (/ 0.0 0.0)) :when (= t 3))))
    ((Zu) -1.0) ((Auf x) x)))
```

Ist der Zustand derselbe Fall wie der davor, hat der Teil einen alten Wert, und den behält er ([[FINITE-05]]):

```fuga clean value=2.0,2.0,NaN,2.0
(defenum Z (Auf Float))
(let [t (+ (prev t 0) 1)]
  (match (states (Auf 2.0) ((Auf _) (to (Auf (/ 0.0 0.0)) :when (= t 3))))
    ((Auf x) x)))
```

Ein `back-to` führt zu dem, was die Zelle von dem früheren Zustand hält:

```fuga clean value=inf,-1.0,0.0
(defenum Z (Zu) (Auf Float))
(let [t (+ (prev t 0) 1)]
  (match (states (Auf (/ 1.0 0.0))
           ((Auf _) (to (Zu) :when (= t 2)))
           ((Zu) (back-to (Auf _) :when (= t 3))))
    ((Zu) -1.0) ((Auf x) x)))
```

Unter `:nan-guard false` bleibt der Zustand, wie er ist ([[ISLAND-43]]):

```fuga clean value=0.0,1.0,1.0,1.0
(defenum Z (Auf Float))
(defisland a :tick 60 :nan-guard false :out [(rest Float :init 0.0)]
  (send (match (states (Auf (/ 1.0 0.0)) ((Auf _) (to (Auf 1.0) :when false))) ((Auf x) (if (finite? x) 7.0 1.0))) -> rest))
(port a rest)
```

Nimmt ein Swap es weg, gilt ab da auch hier, dass der Teil nie endlich war ([[SWAP-68]]); `main` liest es einen Tick später:

```fuga clean value=0.0,1.0,1.0,7.0
(defenum Z (Auf Float))
(defisland a :tick 60 :nan-guard false :out [(rest Float :init 0.0)]
  (send (match (states (Auf (/ 1.0 0.0)) ((Auf _) (to (Auf 1.0) :when false))) ((Auf x) (if (finite? x) 7.0 1.0))) -> rest))
(port a rest)
;; === swap 2
(defenum Z (Auf Float))
(defisland a :tick 60 :out [(rest Float :init 0.0)]
  (send (match (states (Auf (/ 1.0 0.0)) ((Auf _) (to (Auf 1.0) :when false))) ((Auf x) (if (finite? x) 7.0 1.0))) -> rest))
(port a rest)
```

Ebenso für den Zustand, zu dem ein `back-to` führt; er gilt in Tick 4 wieder:

```fuga clean value=0.0,1.0,-1.0,-1.0,7.0
(defenum Z (Zu) (Auf Float))
(defisland a :tick 60 :nan-guard false :out [(rest Float :init 0.0)]
  (let [t (+ (prev t 0) 1)]
    (send (match (states (Auf (/ 1.0 0.0)) ((Auf _) (to (Zu) :when (= t 2))) ((Zu) (back-to (Auf _) :when (= t 4))))
            ((Zu) -1.0) ((Auf x) (if (finite? x) 7.0 1.0))) -> rest)))
(port a rest)
;; === swap 3
(defenum Z (Zu) (Auf Float))
(defisland a :tick 60 :out [(rest Float :init 0.0)]
  (let [t (+ (prev t 0) 1)]
    (send (match (states (Auf (/ 1.0 0.0)) ((Auf _) (to (Zu) :when (= t 2))) ((Zu) (back-to (Auf _) :when (= t 4))))
            ((Zu) -1.0) ((Auf x) (if (finite? x) 7.0 1.0))) -> rest)))
(port a rest)
```
