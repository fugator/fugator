---
type: rule
id: STATES-32
title: "Keine Events"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.value` in [[94-states]]"
---
# STATES-32 Keine Events

> Fehlt in einem Tick der Wert hinter `:events`, kommt in ihm kein Event an.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 4). Der Zustand gilt weiter, und die Zeilen ohne `:on` gehen:

```fuga clean value=1,1,3,3 unfinished=4
(defenum Z (A) (B) (C))
(defenum T (Los))
(let [n (+ (prev n -1) 1)]
  (match (states (A) :events _
           ((A) (to (B) :on (Los)) (to (C) :when (= n 2))))
    ((A) 1) ((B) 2) ((C) 3)))
```
