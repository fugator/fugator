---
type: rule
id: STATES-14
title: "Was nicht passt, ist weg"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.goes_on` in [[94-states]]"
---
# STATES-14 Was nicht passt, ist weg

> Ein Event, auf das keine Zeile passt, ist verbraucht.

S12 des Pakets ([[ADR-0145]], Karte 2). `(Halt)` steht vor `(Go)` und hält es nicht auf; und es wirkt später nicht mehr, wenn eine Zeile darauf passte:

```fuga clean value=1,2,2,2
(defenum Z (A) (B) (C))
(defenum T (Go) (Halt))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op) ((A) (to (B) :on (Go))) ((B) (to (C) :on (Halt))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 1 pult op (Halt)
;; @ 1 pult op (Go)
```

Ebenso, wenn nichts anderes kommt:

```fuga clean value=1,1,2,2
(defenum Z (A) (B) (C))
(defenum T (Halt))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op) ((A) (to (B) :after 0.0333)) ((B) (to (C) :on (Halt))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 1 pult op (Halt)
```
