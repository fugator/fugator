---
type: rule
id: STATES-18
title: "Zustand hinter einer Zeile"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.ask` in [[94-states]], mit `begun` ([[STEP-18]])"
---
# STATES-18 Zustand hinter einer Zeile

> Zustand hinter `:when` und `:after` beginnt neu, wenn das Muster der Gruppe wieder passt, und geht nach einem `back-to` weiter, wo er stand.

Der zweite Teil von S15 des Pakets ([[ADR-0145]], P5, R8). Das ist eine Ausnahme von [[PREV-03]] wie bei einem Schritt eines Ablaufs ([[STEP-18]]). Ruhig ist es, bis zwei Ticks lang niemand da war; nach jedem Locken zählt die Zeit neu, obwohl niemand kam. Fröre sie ein, lockte das Foyer nach einem Tick Ruhe schon wieder:

```fuga clean value=1,1,1,2,2,1,1,1,2,2,1
(defenum Z (Ruhig) (Locken))
(let [leer true]
  (match (states (Ruhig)
           ((Ruhig) (to (Locken) :when (> (time-true leer) (seconds 0.034))))
           ((Locken) (to (Ruhig) :after 0.0333)))
    ((Ruhig) 1) ((Locken) 2)))
```

Solange das Muster passt, geht er weiter, auch wenn der Zustand wechselt. Der Zähler unter `_` steht in Tick 3 bei 3, der in `(A)` beginnt in Tick 2 wieder bei 0:

```fuga clean value=1,2,1,3,3
(defenum Z (A) (B) (C))
(match (states (A)
         (_ (to (C) :when (= (let [k (+ (prev k -1) 1)] k) 3)))
         ((A) (to (B) :when (= (let [k (+ (prev k -1) 1)] k) 1)))
         ((B) (to (A) :when true)))
  ((A) 1) ((B) 2) ((C) 3))
```

Nach einem `back-to` geht er weiter. In `(A)` zählt `time-true` bis zum Halt in Tick 2 einen Tick; in Tick 5 geht es bei zwei weiter, und in Tick 6 sind es drei:

```fuga clean value=1,1,3,3,3,1,2
(defenum Z (A) (B) (Pause))
(defenum T (Halt) (Weiter))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         ((A) (to (B) :when (> (time-true true) (seconds 0.034))) (to (Pause) :on (Halt)))
         ((Pause) (back-to (A) :on (Weiter))))
  ((A) 1) ((B) 2) ((Pause) 3))
;; @ 3 pult op (Halt)
;; @ 9 pult op (Weiter)
```

`(entered?)` fragt dort nach dem Kontext um das `states`, denn eine Gruppe ist kein Zweig eines `if` oder `match` ([[ENTER-02]]):

```fuga clean value=1,1,1
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :when (entered?)))) ((A) 1) ((B) 2))
```

Das gilt auch, wo in einem späteren Tick zum ersten Mal jemand danach fragt; hier hält ein `prev` in `(B)`, was `(entered?)` im Tick davor war:

```fuga clean value=1,2,2,2,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (states (A)
           ((A) (to (B) :when (= n 1)))
           ((B) (to (A) :when (let [e (entered?)] (prev e false)))))
    ((A) 1) ((B) 2)))
```
