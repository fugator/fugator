---
type: rule
id: NATIVE-32
title: "`:snapshot` ohne Zustand"
status: decided
diagnostic: E-FORM-03
implementation: "`code_fault` in [[NATIVE-25]]"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-32 `:snapshot` ohne Zustand

> `:snapshot` ohne `:state :opaque` ist `E-FORM-03`.

Satz N32 zu P7 ([[ADR-0131]]): Wo kein Zustand ist, gibt es nichts zu sichern. Der Befund steht an der Angabe.

```fuga finding=E-FORM-03@3
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f"
  :snapshot)
1
```

```fuga clean open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f"
  :snapshot :state :opaque)
1
```
