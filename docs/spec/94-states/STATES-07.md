---
type: rule
id: STATES-07
title: "Was hinter dem Ziel steht"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-FORM-03
implementation: "`line_parts` in [[94-states]]"
---
# STATES-07 Was hinter dem Ziel steht

> Hinter dem Ziel steht mindestens eines von `:on m`, `:after t` und `:when c`, jedes höchstens einmal und `:on` nicht neben `:after`; sonst ist es `E-FORM-03`.

S6 des Pakets ([[ADR-0145]], Karte 1).

```fuga finding=E-FORM-03@4,E-FORM-03@5,E-FORM-03@6,E-FORM-03@7,E-FORM-03@8
(defenum Z (A) (B))
(let [e 1]
 (states (A) :events e ((A)
  (to (B))
  (to (B) :on (Go) :after 1.0)
  (to (B) :when true :when false)
  (to (B) :while true)
  (to (B) :when))))
```

Nebeneinander gehen `:on` und `:when`, auch in dieser Folge:

```fuga clean value=1,1,1,1,2
(defenum Z (A) (B))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(let [n (+ (prev n -1) 1)]
  (match (states (A) :events (port pult op) ((A) (to (B) :when (> n 2) :on (Tipp)))) ((A) 1) ((B) 2)))
;; @ 3 pult op (Tipp)
;; @ 7 pult op (Tipp)
```
