---
type: rule
id: STATES-27
title: "Kein `:on` ohne Events"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-FORM-03
implementation: "`miswritten` in [[94-states]]"
---
# STATES-27 Kein `:on` ohne Events

> Eine Zeile mit `:on` steht nur in einem `states` mit `:events`; sonst ist es `E-FORM-03`.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2). Ohne `:events` träfe die Zeile nie zu.

```fuga finding=E-FORM-03@3
(defenum Z (A) (B))
(states (A)
  ((A) (to (B) :on (Go))))
```

Umgekehrt darf `:events` stehen, auch wenn noch keine Zeile darauf wartet:

```fuga clean value=1,2
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op) ((A) (to (B) :when true))) ((A) 1) ((B) 2))
;; @ 1 pult op (Go)
```
