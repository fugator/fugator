---
type: rule
id: STEP-45
title: "Kein Name für eine Funktion"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-FUNKTION-02
implementation: "`type_ways` in [[91-sequences]]"
---
# STEP-45 Kein Name für eine Funktion

> Ein Name, den ein Ablauf hält, ist keine Funktion; sonst ist es `E-FUNKTION-02`.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu S22. Der Name hält seinen Wert über Ticks, und eine Funktion in einer Zelle gibt es nicht ([[FN-19]]):

```fuga finding=E-FUNKTION-02@2
(sequence
  (let [f (fn [x] (+ x 1))]
    (wait 0.05)
    (send (f 1) -> p)))
```

Das `let` steht außerhalb des Ablaufs richtig:

```fuga clean effects=-,-,-,2->p,-
(let [f (fn [x] (+ x 1))]
  (sequence (wait 0.05) (send (f 1) -> p)))
```

Ein `let` ohne Schritt darin ist eine Handlung und hält nichts:

```fuga clean effects=2->p,-
(sequence (let [f (fn [x] (+ x 1))] (send (f 1) -> p)))
```
