---
type: rule
id: STATES-19
title: "Zurück"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.value` und `Tick.leads` in [[94-states]]"
---
# STATES-19 Zurück

> `(back-to m …)` führt zu dem letzten Zustand, auf den `m` passte, und dessen Zeit geht dort weiter, wo sie stand; gab es keinen oder gilt er schon, trifft die Zeile nicht zu.

S16 des Pakets ([[ADR-0145]], Karte 3). Eine Show macht Pause. Der Akt, der lief, kommt wieder, und seine vier Ticks zählen über die Pause hinweg: zwei davor (Tick 1 und 2), zwei danach:

```fuga clean value=1,2,2,9,9,9,2,2,3
(defenum Akt (Intro) (Malen))
(defenum Z (Aus) (Show Akt) (Pause))
(defenum T (Go) (Halt) (Weiter))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (Aus) :events (port pult op)
         ((Aus) (to (Show (Intro)) :on (Go)))
         ((Show (Intro)) (to (Show (Malen)) :after 0.0666))
         ((Show _) (to (Pause) :on (Halt)))
         ((Pause) (back-to (Show _) :on (Weiter))))
  ((Aus) 1) ((Show (Intro)) 2) ((Show (Malen)) 3) ((Pause) 9))
;; @ 1 pult op (Go)
;; @ 5 pult op (Halt)
;; @ 11 pult op (Weiter)
```

Galt noch keiner, trifft die Zeile nicht zu, und das Event ist verbraucht:

```fuga clean value=3,3,3,1
(defenum Z (A) (B) (C))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (C) :events (port pult op)
         ((C) (back-to (B) :on (Tipp)) (to (A) :after 0.05))
         ((A) (to (B) :on (Tipp))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 3 pult op (Tipp)
```

Gilt er schon, läuft seine Zeit weiter; die nächste Zeile, auf die das Event passt, kommt an die Reihe:

```fuga clean value=1,1,1,2
(defenum Z (A) (B))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         (_ (back-to (A) :on (Tipp)))
         ((A) (to (B) :after 0.05)))
  ((A) 1) ((B) 2))
;; @ 3 pult op (Tipp)
```

```fuga clean value=1,1,3
(defenum Z (A) (B) (C))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         (_ (back-to (A) :on (Tipp)) (to (C) :on (Tipp)))
         ((A) (to (B) :after 0.05)))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 3 pult op (Tipp)
```

Auch nach einem `:after` geht sie dort weiter, wo sie stand; ein Rest zählt nicht dazu ([[STATES-15]]). Hier dauert `(B)` 2,52 Ticks und endet in Tick 5, und die Zeit in `(A)` geht von einem Tick auf zwei:

```fuga clean value=0,1,0,1,2,2,3
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)
      z (states (A) ((A) (to (B) :when (= n 2))) ((B) (back-to (A) :after 0.042)))]
  (round-int (* 60.0 (seconds (state-time z)))))
```

Welche Zustände galten, hält das `states` und nicht die Zeile. Zieht jemand den Pfeil erst während der Pause, führt er zurück:

```fuga clean value=1,1,2,2,2,2,1,1
(defenum Z (Lauf) (Pause))
(let [n (+ (prev n -1) 1)]
  (match (states (Lauf) ((Lauf) (to (Pause) :when (= n 2)))) ((Lauf) 1) ((Pause) 2)))
;; === swap 4
(defenum Z (Lauf) (Pause))
(let [n (+ (prev n -1) 1)]
  (match (states (Lauf) ((Lauf) (to (Pause) :when (= n 2))) ((Pause) (back-to (Lauf) :when (> n 5)))) ((Lauf) 1) ((Pause) 2)))
```

Ebenso, wenn er in der Pause das Muster weiter macht. Zuletzt lief `(Show (Malen))`:

```fuga clean value=1,2,3,3,3,2,2
(defenum Akt (Intro) (Malen))
(defenum Z (Show Akt) (Pause))
(let [n (+ (prev n -1) 1)]
  (match (states (Show (Intro))
           ((Show (Intro)) (to (Show (Malen)) :when true))
           ((Show (Malen)) (to (Pause) :when (= n 2)))
           ((Pause) (back-to (Show (Intro)) :when (= n 5))))
    ((Show (Intro)) 1) ((Show (Malen)) 2) ((Pause) 3)))
;; === swap 4
(defenum Akt (Intro) (Malen))
(defenum Z (Show Akt) (Pause))
(let [n (+ (prev n -1) 1)]
  (match (states (Show (Intro))
           ((Show (Intro)) (to (Show (Malen)) :when true))
           ((Show (Malen)) (to (Pause) :when (= n 2)))
           ((Pause) (back-to (Show _) :when (= n 5))))
    ((Show (Intro)) 1) ((Show (Malen)) 2) ((Pause) 3)))
```

Von Zuständen, die sich nur in einem Payload unterscheiden, der kein Enum ist, zählt immer der letzte, denn kein Muster kennt sie auseinander:

```fuga clean value=1,2,3,0,3,4
(defenum Z (Zahl Int) (Pause))
(let [n (+ (prev n -1) 1)]
  (match (states (Zahl 1)
           ((Zahl k) (to (Pause) :when (= n 3)) (to (Zahl (+ k 1)) :when true))
           ((Pause) (back-to (Zahl _) :when true)))
    ((Zahl k) k) ((Pause) 0)))
```

Galt nie ein Zustand, auf den das Muster passt, trifft die Zeile auch nach einem Swap nicht zu:

```fuga clean value=1,2,3,3,1,2
(defenum Z (A) (B) (C))
(match (states (A)
         ((A) (to (B) :when true)) ((B) (to (C) :when true))
         ((C) (back-to (A) :after 0.0333)))
  ((A) 1) ((B) 2) ((C) 3))
```

```fuga clean value=1,2,3,3,3,3
(defenum Z (A) (B) (C) (D))
(match (states (A)
         ((A) (to (B) :when true)) ((B) (to (C) :when true))
         ((C) (back-to (A) :after 0.0333)) ((D) (to (D) :when true)))
  ((A) 1) ((B) 2) ((C) 3) ((D) 4))
;; === swap 3
(defenum Z (A) (B) (C) (D))
(match (states (A)
         ((A) (to (B) :when true)) ((B) (to (C) :when true))
         ((C) (back-to (D) :after 0.0333)) ((D) (to (D) :when true)))
  ((A) 1) ((B) 2) ((C) 3) ((D) 4))
```

Zwei Zustände desselben Falls mit verschiedenem Payload sind zwei. Hier war `(Show (Malen))` der letzte, und zurück geht es zu `(Show (Intro))`, das drei Ticks gegolten hat; nach dem nächsten ist es wieder zu Ende:

```fuga clean value=1,1,1,2,2,9,1,2
(defenum Akt (Intro) (Malen))
(defenum Z (Show Akt) (Pause))
(defenum T (Halt) (Vorn))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (Show (Intro)) :events (port pult op)
         ((Show (Intro)) (to (Show (Malen)) :after 0.05))
         ((Show _) (to (Pause) :on (Halt)))
         ((Pause) (back-to (Show (Intro)) :on (Vorn))))
  ((Show (Intro)) 1) ((Show (Malen)) 2) ((Pause) 9))
;; @ 9 pult op (Halt)
;; @ 11 pult op (Vorn)
```

Von zweien, auf die jedes Muster gleich passt, hält ein `states` nur den letzten. So wächst nicht, was es hält, auch wenn eine Show Monate läuft:

```pycon
>>> [alike(Case('Runde', (3,)), Case('Runde', (4,))), alike(Case('Show', (Case('Intro', ()),)), Case('Show', (Case('Malen', ()),)))]
[True, False]
```
