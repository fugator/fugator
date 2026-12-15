---
type: rule
id: MOD-21
title: "x/name meint name aus dem Modul mit :as x"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`meaning` in [[70-modules]] schreibt `x/name` auf den Namen von `name` aus dem Modul unter `x` um"
---
# MOD-21 x/name meint name aus dem Modul mit :as x

> Ein Name mit Vorsatz `x/name` meint `name` aus dem Modul, das ein `use` dieses Moduls mit `:as x` nennt.

N21 zu F6, Karte 6 ([[ADR-0073]]).

Das Beispiel aus T1 ([[ADR-0075]]): `glow` aus `fx` gibt 5.0, `l/glow` aus `licht` 1.5:

```fuga clean value=6.5
(module haupt)
(use fx)
(use licht :as l)
(+ (glow 1.0) (l/glow 1.0))
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

Nennt `:as` ein Modul, das nicht im Programm steht, hält das Modell an seinem `use` an (Kasten `library-modules` in [[70-modules]]); was `c/glow` meint, sagt erst die Bibliothek:

```fuga clean open=library-modules
(module haupt)
(use core :as c)
(c/glow 1.0)
```
