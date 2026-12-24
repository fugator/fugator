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

In einem `states` hinter `:when` meint `(state-time)` in dessen Zeile dessen Zustand, in seinem `start` den der Zeile darum. Eine `Duration` ist kein `Float`:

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
