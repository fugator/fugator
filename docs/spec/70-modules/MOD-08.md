---
type: rule
id: MOD-08
title: ":only bringt nur die genannten Namen"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` in [[70-modules]] lässt hinter `:only` nur die genannten Namen durch"
---
# MOD-08 :only bringt nur die genannten Namen

> `(use m :only [a b])` bringt von den Namen von `m` nur `a` und `b`.

N8 zu F3, Karte 3 ([[ADR-0073]]).

```fuga clean value=5.0
(module haupt)
(use fx :only [glow])
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

`helfer` bringt das `use` nicht; `fx` trägt ihn, das Wurzelmodul sieht ihn nicht ([[MOD-13]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :only [glow])
(helfer 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```
