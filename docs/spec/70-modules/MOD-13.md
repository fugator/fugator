---
type: rule
id: MOD-13
title: "Ein Name, den das Modul nicht sieht"
status: decided
diagnostic: E-NAME-07
decisions:
  - "[[ADR-0073]]"
---
# MOD-13 Ein Name, den das Modul nicht sieht

> Einen Namen, den ein anderes Modul des Programms trägt, den dieses Modul aber nicht sieht, meldet der Prüfer mit `E-NAME-07`.

N13 zu F3, Karte 3 ([[ADR-0073]]).

`anzeige` benutzt `takt`, das Wurzelmodul nur `anzeige`; `use` reicht nichts weiter ([[MOD-48]]), und die Island `zaehl` sieht das Wurzelmodul nicht (F4):

```fuga finding=E-NAME-07@3
(module haupt)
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

Ein privater Name ([[MOD-26]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx)
(helfer 1.0)
;; ---
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Mit `:as` kommt `glow` nur als `f/glow` ([[MOD-19]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :as f)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Sieht das Modul unter dem Namen etwas Eingebautes, meint der Name das: `sum` ist hier das eingebaute, und `stat` gehört nicht zum Programm ([[MOD-33]]); mit `mitte` dazu wäre es dasselbe ([[MOD-02]]):

```fuga clean value=6
(module haupt)
(sum [1 2 3])
;; ---
(module stat)
(defop sum [(xs (List Int))] -> Int 0)
```

Bindet das Modul den Namen selbst, meint er die Bindung ([[LET-08]]):

```fuga clean value=2.0
(module haupt)
(use fx)
(let [helfer 2.0] helfer)
;; ---
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

## Modell

```python
@rule('MOD-13')
def not_seen(facts):
    return forced_findings(facts, 'E-NAME-07', False)
```
