---
type: rule
id: STATES-20
title: "Die Zeit in einer Zeile"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`eval_state_time` in [[94-states]]"
---
# STATES-20 Die Zeit in einer Zeile

> `(state-time)` hinter `:when` einer Zeile ist die Zeit des Zustands, der gilt, eine `Duration`.

Aus S17 des Pakets ([[ADR-0145]], P7). Die Zeit geht weiter, solange der Zustand gilt; was hinter `:after` steht, ließe sich damit auch so schreiben:

```fuga clean value=1,1,1,2
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :when (> (state-time) (seconds 0.04))))) ((A) 1) ((B) 2))
```

Auch neben `:on`: Ein Tipp gilt erst, wenn `(A)` drei Ticks alt ist.

```fuga clean value=1,1,1,1,2
(defenum Z (A) (B))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op) ((A) (to (B) :on (Tipp) :when (> (state-time) (seconds 0.04))))) ((A) 1) ((B) 2))
;; @ 3 pult op (Tipp)
;; @ 7 pult op (Tipp)
```

Sie zählt eine Pause nicht mit, wenn ein `back-to` zurückführt ([[STATES-19]]). Hier läuft die Show ab Tick 4, Pause ist in den Ticks 8 bis 16, und nach 0,3 Sekunden Show, in Tick 31, geht es in den Standby:

```fuga clean value=1,1,1,1,2,2,2,2,3,3,3,3,3,3,3,3,3,2,2,2,2,2,2,2,2,2,2,2,2,2,2,4
(defenum Z (Aus) (Show) (Pause) (Standby))
(defenum T (Go) (Anhalten) (Weiter))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (Aus) :events (port pult op)
         ((Aus) (to (Show) :on (Go)))
         ((Show) (to (Pause) :on (Anhalten)) (to (Standby) :when (>= (seconds (state-time)) 0.3)))
         ((Pause) (back-to (Show) :on (Weiter))))
  ((Aus) 1) ((Show) 2) ((Pause) 3) ((Standby) 4))
;; @ 7 pult op (Go)
;; @ 15 pult op (Anhalten)
;; @ 33 pult op (Weiter)
```

Steht ein `states` hinter dem `:when` eines anderen, gehört `(state-time)` zum inneren. Dessen Zeit beginnt mit dem äußeren Zustand neu:

```fuga clean value=1,1,2,1,1,2
(defenum Z (A) (B))
(match (states (A)
         ((A) (to (B) :when (is (states (A) ((A) (to (B) :when (> (state-time) (seconds 0.02))))) B)))
         ((B) (to (A) :when true)))
  ((A) 1) ((B) 2))
```

Eine `Duration` ist kein `Float`:

```fuga finding=E-TYP-09@2
(defenum Z (A) (B))
(states (A) ((A) (to (B) :when (>= (state-time) 0.05))))
```

`state-time` gehört zur Kernform und liegt wie `became?` in keinem Modul ([[STATE-01]]):

```fuga finding=E-NAME-07@3
(use core :as c)
(defenum Z (A) (B))
(states (A) ((A) (to (B) :when (>= (c/state-time) (seconds 0.05)))))
```
