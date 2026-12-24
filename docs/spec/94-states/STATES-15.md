---
type: rule
id: STATES-15
title: "Der Rest einer Zeit"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.goes_on` in [[94-states]]"
---
# STATES-15 Der Rest einer Zeit

> Mit einem Wechsel durch `(to …)` beginnt die Zeit des neuen Zustands; war es eine Zeile mit `:after`, an dem Zeitpunkt, an dem ihre Zeit ablief, höchstens ein `tick-dt` vor dem Tick.

S13 des Pakets ([[ADR-0145]], P4), wie bei einem Ablauf ([[STEP-10]]). Nach einem `back-to` geht die Zeit weiter, statt zu beginnen ([[STATES-19]]). 0.125 Sekunden sind siebeneinhalb Ticks; die Wechsel liegen in den Ticks 7, 15, 22, 30 und 37:

```fuga clean value=1,1,1,1,1,1,1,2,2,2,2,2,2,2,2,1,1,1,1,1,1,1,2,2,2,2,2,2,2,2,1,1,1,1,1,1,1,2
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :after 0.125)) ((B) (to (A) :after 0.125))) ((A) 1) ((B) 2))
```

Kommt er erst später zu seinem Wechsel, zählt höchstens ein `tick-dt`. In `(A)` war die Zeit in Tick 1 um, gewechselt hat er in Tick 4; aus `(B)` geht es nach zwei Ticks weniger einem:

```fuga clean value=1,1,1,1,2,3
(defenum Z (A) (B) (C))
(let [n (+ (prev n -1) 1)]
  (match (states (A) ((A) (to (B) :after 0.0166 :when (= n 4))) ((B) (to (C) :after 0.0333)))
    ((A) 1) ((B) 2) ((C) 3)))
```

Nach jeder anderen Zeile beginnt sie mit dem Tick, und zwar genau:

```fuga clean value=1,1,1,1,2,2,3
(defenum Z (A) (B) (C))
(let [n (+ (prev n -1) 1)]
  (match (states (A) ((A) (to (B) :when (= n 4))) ((B) (to (C) :after 0.0333)))
    ((A) 1) ((B) 2) ((C) 3)))
```

```fuga clean value=true,true,true,false
(defenum Z (A) (B) (C))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(let [z (states (A) :events (port pult op) ((A) (to (B) :on (Go))) ((B) (to (C) :when true)))]
  (= (state-time z) (seconds 0.0)))
;; @ 1 pult op (Go)
```
