---
type: rule
id: FINITE-27
title: "Ein Event, das nicht auf ein `states` wartet"
status: decided
decisions:
  - "[[ADR-0176]]"
implementation: "`Tick.value` in [[94-states]]"
---
# FINITE-27 Ein Event, das nicht auf ein `states` wartet

> Ein Event, in dem eine Zahl nicht endlich ist, wartet in einem `states` nicht auf den nächsten Tick.

Satz aus [[ADR-0176]], so wie er bis dahin als Auslegung von [[STATE-47]] stand. Hinter einem Event, das den Zustand gewechselt hat, warten die anderen ([[STATES-13]]), und damit überdauern sie den Tick. Für `gather` sagt [[STATE-47]], was dann gilt: Ein Event hat keinen alten Wert, und eine 0 darin wäre ein Event, das es nie gab. In dem Tick, in dem es kommt, zählt es wie jedes andere; `e` ist hier 1 und 2, und aus der 2 wird Unendlich:

```fuga clean value=1,2,2,2
(defenum Z (A) (B) (C))
(defisland ohr :tick 60 :out [(beat (Events Int))]
  (let [n (+ (prev n 0) 1)] (when (= n 1) (do (send 1 -> beat) (send 2 -> beat)))))
(match (states (A) :events (for-each [e (port ohr beat)] (if (= e 2) (/ 1.0 0.0) (float e)))
         ((A) (to (B) :on _))
         ((B) (to (C) :on _)))
  ((A) 1) ((B) 2) ((C) 3))
```

Kommt es zuerst, wechselt es den Zustand, und das andere wartet:

```fuga clean value=1,2,3,3
(defenum Z (A) (B) (C))
(defisland ohr :tick 60 :out [(beat (Events Int))]
  (let [n (+ (prev n 0) 1)] (when (= n 1) (do (send 1 -> beat) (send 2 -> beat)))))
(match (states (A) :events (for-each [e (port ohr beat)] (if (= e 1) (/ 1.0 0.0) (float e)))
         ((A) (to (B) :on _))
         ((B) (to (C) :on _)))
  ((A) 1) ((B) 2) ((C) 3))
```

In einer Island mit `:nan-guard false` wartet auch dieses ([[ISLAND-43]]); `main` liest es einen Tick später:

```fuga clean value=0,1,2,3
(defenum Z (A) (B) (C))
(defisland ohr :tick 60 :out [(beat (Events Int))]
  (let [n (+ (prev n 0) 1)] (when (= n 1) (do (send 1 -> beat) (send 2 -> beat)))))
(defisland a :tick 60 :nan-guard false :out [(n Int :init 0)]
  (send (match (states (A) :events (for-each [e (port ohr beat)] (if (= e 1) 1.0 (/ 1.0 0.0)))
                 ((A) (to (B) :on _))
                 ((B) (to (C) :on _)))
          ((A) 1) ((B) 2) ((C) 3)) -> n))
(port a n)
```

Nimmt ein Swap die Angabe weg, während es wartet, geht es verloren ([[SWAP-68]]):

```fuga clean value=0,1,2,2
(defenum Z (A) (B) (C))
(defisland ohr :tick 60 :out [(beat (Events Int))]
  (let [n (+ (prev n 0) 1)] (when (= n 1) (do (send 1 -> beat) (send 2 -> beat)))))
(defisland a :tick 60 :nan-guard false :out [(n Int :init 0)]
  (send (match (states (A) :events (for-each [e (port ohr beat)] (if (= e 1) 1.0 (/ 1.0 0.0)))
                 ((A) (to (B) :on _))
                 ((B) (to (C) :on _)))
          ((A) 1) ((B) 2) ((C) 3)) -> n))
(port a n)
;; === swap 2
(defenum Z (A) (B) (C))
(defisland ohr :tick 60 :out [(beat (Events Int))]
  (let [n (+ (prev n 0) 1)] (when (= n 1) (do (send 1 -> beat) (send 2 -> beat)))))
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (match (states (A) :events (for-each [e (port ohr beat)] (if (= e 1) 1.0 (/ 1.0 0.0)))
                 ((A) (to (B) :on _))
                 ((B) (to (C) :on _)))
          ((A) 1) ((B) 2) ((C) 3)) -> n))
(port a n)
```
