---
type: rule
id: STATES-08
title: "Ein Event"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.by_event` in [[94-states]]"
---
# STATES-08 Ein Event

> `:on m` trifft zu, wenn ein Event aus `e` auf das Muster `m` passt.

Der erste Teil von S7 des Pakets ([[ADR-0145]], Karte 1).

```fuga clean value=1,1,2,2,1
(defenum Z (A) (B))
(defenum T (Tipp) (Stufe Int) (Weiter))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         ((A) (to (B) :on (Stufe k)))
         ((B) (to (A) :on (Tipp))))
  ((A) 1) ((B) 2))
;; @ 1 pult op (Tipp)
;; @ 3 pult op (Stufe 1)
;; @ 5 pult op (Stufe 2)
;; @ 7 pult op (Tipp)
```

Im Körper eines `every-when` liest ein `states` keine Events, wie jeder Leser dort ([[EVERY-11]]):

```fuga finding=E-TAKT-01@4
(defenum Z (A) (B))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (every-when (pulse-every 2)
         (states (A) :events (port pult op) (_ (to (B) :on (Tipp)))))
  ((A) 1) ((B) 2))
```
