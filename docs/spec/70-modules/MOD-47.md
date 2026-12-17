---
type: rule
id: MOD-47
title: "Module im Kreis"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`reached` in [[70-modules]] nimmt jedes Modul einmal, auch über einen Kreis von `use`"
---
# MOD-47 Module im Kreis

> Zwei Module dürfen einander benutzen, auch über weitere Module.

N52 zu P5 ([[ADR-0073]]).

`a` ist das Wurzelmodul und benutzt `b`, `b` benutzt `a`:

```fuga clean value=3.0
(module a)
(use b)
(defop f [] -> Float (+ (g) 1.0))
(f)
;; ---
(module b)
(use a)
(defop g [] -> Float 2.0)
```

Über ein drittes Modul:

```fuga clean value=3.0
(module a)
(use b)
(defop f [] -> Float (+ (g) 1.0))
(f)
;; ---
(module b)
(use c)
(defop g [] -> Float (h))
;; ---
(module c)
(use b)
(defop h [] -> Float 2.0)
```
