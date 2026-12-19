---
type: rule
id: MOD-52
title: "Ein fehlendes Modul und was daran hängt"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` in [[70-modules]] merkt sich ein solches `use` (`outside`), und `meaning` und `modules_read` melden dann kein `E-NAME-07`"
---
# MOD-52 Ein fehlendes Modul und was daran hängt

> Nennt ein Modul ein `use`, dessen Modul es nicht gibt, meldet der Prüfer in diesem Modul keinen Namen mit `E-NAME-07`.

N57 zu Z3 ([[ADR-0073]]).

`fehlt` ist kein Modul der Bibliothek ([[LIB-01]]); an `zaehl` meldet der Prüfer kein `E-NAME-07`, nur `E-MODUL-01` in Zeile 2 ([[MOD-46]]):

```fuga finding=E-MODUL-01@2
(module haupt)
(use fehlt)
(use anzeige)
(port zaehl n)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
;; ---
(module anzeige)
(use takt)
(defop stand [] -> Int (port zaehl n))
```

Der Leser lässt in einem solchen Modul jeden Befund `E-NAME-07` aus ([[70-modules]], `meaning`), auch an einem Namen mit dem Vorsatz eines solchen Moduls:

```fuga finding=E-MODUL-01@2
(module haupt)
(use fehlt :as q)
(q/glow 1.0)
```

Das gilt auch für einen Namen hinter `:only` ([[MOD-09]]) und einen Namen mit Vorsatz ([[MOD-23]]):

```fuga finding=E-MODUL-01@2
(module haupt)
(use fehlt)
(use fx :only [weich])
(q/glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```
