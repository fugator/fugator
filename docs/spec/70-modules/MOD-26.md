---
type: rule
id: MOD-26
title: ":private behält einen Namen im Modul"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`private` und `public` in [[70-modules]]"
---
# MOD-26 :private behält einen Namen im Modul

> Einen Namen, den `(module m :private [a …])` nennt, sieht nur das Modul `m`.

N26 zu F8, Karte 8 ([[ADR-0073]]).

`glow` ruft `helfer` in seinem eigenen Modul:

```fuga clean value=5.0
(module haupt)
(use fx)
(glow 1.0)
;; ---
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Das Wurzelmodul sieht `helfer` nicht ([[MOD-13]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx)
(helfer 1.0)
;; ---
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Eine private Island läuft wie jede andere; nur ihren Namen sieht kein anderes Modul:

```fuga clean value=0,1,1,1
(module haupt)
(use takt)
(stand)
;; ---
(module takt :private [zaehl])
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defop stand [] -> Int (port zaehl n))
```

Ebenso eine private Deklaration:

```fuga clean value=1.0,1.0
(module haupt)
(use pult)
(stand)
;; ---
(module pult :private [hell])
(Control hell :default 1.0)
(defop stand [] -> Float (control hell))
```

```fuga finding=E-NAME-07@3
(module haupt)
(use pult)
(control hell)
;; ---
(module pult :private [hell])
(Control hell :default 1.0)
```
