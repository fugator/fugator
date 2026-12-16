---
type: rule
id: MOD-14
title: "Islands und Deklarationen über use"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` in [[70-modules]] sammelt die Islands, die ein Modul sieht, `island_words` die Islands, die es liest; an einer Deklaration hält das Modell am Kasten `library` an"
---
# MOD-14 Islands und Deklarationen über use

> Der Name einer Island oder einer Deklaration gilt in ihrem Modul und in jedem Modul, in das `use` ihn bringt.

N14 zu F4, Karte 4 ([[ADR-0073]]).

```fuga clean value=0,1,1,1
(module haupt)
(use takt)
(port zaehl n)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

Ebenso hinter `:from` ([[PORT-01]]):

```fuga clean value=0,0,1,1
(module haupt)
(use takt)
(defisland w :tick 60 :in [(n Int :init 0 :from zaehl)] :out [(y Int :init 0)] (send n -> y))
(port w y)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

`anzeige` sieht `zaehl` über sein `use`:

```fuga clean value=0,1,1,1
(module haupt)
(use anzeige)
(stand)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
;; ---
(module anzeige)
(use takt)
(defop stand [] -> Int (port zaehl n))
```
