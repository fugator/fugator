---
type: rule
id: STEP-39
title: "Wo eine Frist steht"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-FORM-03
implementation: "`waiting_parts` in [[91-sequences]]"
---
# STEP-39 Wo eine Frist steht

> `:timeout` steht an einem `wait-for` oder an einem `stay` mit `:until` und ohne `:for`; sonst ist es `E-FORM-03`.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu S13. Neben `:for` hieße eine Frist zweimal dasselbe, und ohne `:until` gäbe es nichts, was sie überholen könnte:

```fuga finding=E-FORM-03@1
(sequence (stay 1 :timeout 1.0) (stay 2))
```

```fuga finding=E-FORM-03@2
(let [n (+ (prev n -1) 1)]
  (sequence (stay 1 :for 1.0 :until (= n 3) :timeout 1.0) (stay 2)))
```

```fuga finding=E-FORM-03@1
(sequence (wait 1.0 :timeout 1.0))
```

An beiden erlaubten Stellen, erst an einem `stay`, dann an einem `wait-for`; beide Fristen laufen ab:

```fuga clean effects=-,-,-,1->p,-,2->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (stay (nothing) :until (= n 9) :timeout 0.05) (nothing) (send 1 -> p))
    (if (wait-for (= n 9) :timeout 0.0333) (nothing) (send 2 -> p))))
```
