---
type: rule
id: MOD-01
title: "Namen gelten im eigenen Modul und dort, wohin use sie bringt"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` und `meaning` in [[70-modules]]: Der Leser schreibt jedes Wort auf den Namen um, den das Modul definiert oder den `use` bringt; dass ein Name auch vor seiner Definition gilt, gibt danach [[DEFOP-07]]"
---
# MOD-01 Namen gelten im eigenen Modul und dort, wohin use sie bringt

> Der Name eines `defop`, eines Records, eines Enums, eines Falls, eines Interfaces und einer Methode gilt in dem Modul, das ihn definiert, dort auch vor seiner Definition, und in jedem Modul, in das `use` ihn bringt.

N1 zu F1, Karte 1 ([[ADR-0073]]).

Das Wurzelmodul benutzt `fx` und hat einen eigenen `helfer`. `glow` aus `fx` ruft den `helfer` aus `fx`, nicht den des Wurzelmoduls:

```fuga clean value=5.0
(module haupt)
(use fx)
(defop helfer [(x Float)] -> Float (+ x 1.0))
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Im Wurzelmodul meint `helfer` den eigenen ([[MOD-10]]):

```fuga clean value=2.0
(module haupt)
(use fx)
(defop helfer [(x Float)] -> Float (+ x 1.0))
(helfer 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Auch vor seiner Definition: In `fx` steht `glow` hier vor `helfer`:

```fuga clean value=5.0
(module haupt)
(use fx)
(glow 1.0)
;; ---
(module fx)
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
(defop helfer [(x Float)] -> Float (* x 10.0))
```

Ein eigenes Rechenzeichen ist kein Name und gilt in jedem Modul des Programms ([[SIGN-02]], [[SIGN-04]]).
