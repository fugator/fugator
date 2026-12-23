---
type: rule
id: MOD-19
title: ":as bringt die Namen mit Vorsatz"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` in [[70-modules]] merkt sich für `:as x` das Modul unter `x` und bringt keinen Namen ohne Vorsatz"
---
# MOD-19 :as bringt die Namen mit Vorsatz

> `(use m :as x)` bringt jeden öffentlichen Namen von `m` als `x/name` und keinen ohne Vorsatz.

N19 zu F6, Karte 6 ([[ADR-0073]]). Steht am selben `use` ein `:only`, sind es nur die Namen, die es nennt ([[MOD-53]]).

```fuga clean value=5.0
(module haupt)
(use fx :as f)
(f/glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Ohne Vorsatz bringt es nichts ([[MOD-13]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :as f)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Bringt `use` einen Namen nur mit Vorsatz, meint derselbe Name ohne Vorsatz, was das Modul ohne dieses `use` sieht: hier das eingebaute `sum`, nicht das aus `stat`, das immer 0 gibt.

```fuga clean value=6
(module haupt)
(use stat :as s)
(sum [1 2 3])
;; ---
(module stat)
(defop sum [(xs (List Int))] -> Int 0)
```
