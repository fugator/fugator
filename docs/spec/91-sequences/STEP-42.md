---
type: rule
id: STEP-42
title: "Schritte, die dauern, beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`keys_of_steps` in [[STEP-34]]"
---
# STEP-42 Schritte, die dauern, beim Swap

> Einen Schritt, der dauert, paart ein Swap wie einen Warteschritt, aber nie mit einem.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu S28 und S34. Der Ablauf steht in der zweiten Pause; vorn kommt eine dazu, und er bleibt in ihr:

```fuga clean effects=-,-,-,-,-,-,1->p,-
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(sequence (pause 0.0333) (pause 0.0666) (send 1 -> p))
;; === swap 4
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(sequence (pause 0.05) (pause 0.0333) (pause 0.0666) (send 1 -> p))
```

Aus der laufenden Pause wird ein `wait` an derselben Stelle; das ist ein anderer Schritt, und die Stelle ist verloren:

```fuga clean effects=-,-,-,1->p,-
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(sequence (pause 0.05) (send 1 -> p))
;; === swap 1
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(sequence (wait 0.1) (send 1 -> p))
```

```fuga clean effects=-,-,-,-,1->p,-
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(sequence (pause 0.05) (send 1 -> p))
;; === swap 1 confirm
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(sequence (wait 0.05) (send 1 -> p))
```
