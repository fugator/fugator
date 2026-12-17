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

Benutzt das Modul ein Modul der Bibliothek, kann dieses den Namen bringen; welche Namen es hält, weiß das Modell nur, soweit ein Satz sie nennt (W1 in [[ADR-0088]]), und es hält an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(module haupt)
(use fx :as f)
(use ui)
(glow 1.0)
;; ---
(module fx)
(defop glow [(x Float)] -> Float (* x 0.5))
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

Ebenso eine Island hinter `:from` ([[MOD-14]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use anzeige)
(defisland w :tick 60 :in [(n Int :init 0 :from zaehl)] :out [(y Int :init 0)] (send n -> y))
(port w y)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
;; ---
(module anzeige)
(use takt)
(defop stand [] -> Int (port zaehl n))
```

## Modell

Eine Typvariable ist kein Name eines Moduls ([[TYPE-08]]); dass `stat` einen `defop` `t` trägt, den das Wurzelmodul nicht sieht, ändert an ihr nichts:

```fuga clean value=1
(module haupt)
(use mitte)
(defop id [(x t)] -> t x)
(id 1)
;; ---
(module mitte)
(use stat)
(defop m [] -> Int 1)
;; ---
(module stat)
(defop t [] -> Int 2)
```

Ob ein Name klein geschrieben ist, zählt nach seinem ersten Zeichen ([[TYPE-08]]); `tA` ist eine Typvariable:

```fuga clean value=1
(module haupt)
(use mitte)
(defop id [(x tA)] -> tA x)
(id 1)
;; ---
(module mitte)
(use stat)
(defop m [] -> Int 1)
;; ---
(module stat)
(defop tA [] -> Int 2)
```

```python
@rule('MOD-13')
def not_seen(facts):
    return forced_findings(facts, 'E-NAME-07', False)
```
