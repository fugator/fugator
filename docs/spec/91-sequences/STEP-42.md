---
type: rule
id: STEP-42
title: "Andere Schritte beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`keys_of_steps` in [[STEP-34]]"
---
# STEP-42 Andere Schritte beim Swap

> Jeden anderen Schritt paart ein Swap wie einen Warteschritt, aber nur mit einem derselben Art: eine Handlung mit einer Handlung, einen Schritt, der dauert, mit einem, der dauert, eine Form, durch die der Ablauf geht, mit derselben Form.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 4), zu S28 und S34. Handlungen und Formen paart er, weil ein fertiger Ablauf hinter einer stehen kann ([[STEP-50]]) und ein fertiger Teil eines `together` eine sein kann ([[STEP-51]]). Der Ablauf steht in der zweiten Pause; vorn kommt eine dazu, und er bleibt in ihr:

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

Auch derselbe Text macht sie nicht zu einem Paar. Hier steht `(wait 0.05)` in beiden Fassungen, aber in der alten ist es der Aufruf eines eigenen Operators, der dauert ([[STEP-02]]); die alte Fassung läuft weiter und sendet in Tick 3, nach der Bestätigung begänne das Warten in Tick 1 von vorn:

```fuga clean effects=-,-,-,1->p,-
(defop wait [(t Float)] -> Unit
  (sequence (stay (nothing) :for t)))
(sequence (wait 0.05) (send 1 -> p))
;; === swap 1
(sequence (wait 0.05) (send 1 -> p) (send 2 -> p))
```

```fuga clean effects=-,-,-,-,1->p;2->p,-
(defop wait [(t Float)] -> Unit
  (sequence (stay (nothing) :for t)))
(sequence (wait 0.05) (send 1 -> p))
;; === swap 1 confirm
(sequence (wait 0.05) (send 1 -> p) (send 2 -> p))
```
