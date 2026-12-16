---
type: rule
id: MOD-32
title: "Ein Programm ohne module"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`pieces` in [[70-modules]] gibt einem Wurzelmodul ohne `(module …)` keinen Namen"
---
# MOD-32 Ein Programm ohne module

> Ein Programm ohne `(module …)` ist ein Wurzelmodul ohne Namen.

N37 zu P1 ([[ADR-0073]]).

```fuga clean value=3
(+ 1 2)
```

Es darf `use` haben:

```fuga clean value=5.0
(use fx)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```
