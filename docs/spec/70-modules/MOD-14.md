---
type: rule
id: MOD-14
title: "Islands und Deklarationen über use"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` in [[70-modules]] sammelt die Islands und Deklarationen, die ein Modul sieht, `unique_words` die, die es liest; an einer Deklaration, die es nicht kennt, hält das Modell am Kasten `library` an"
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

Ein leerer Eintrag im Kopf einer Island nennt nichts, was ein Modul sehen könnte:

```fuga finding=E-FORM-03@2
(module haupt)
(defisland zaehl :tick 60 :out [()] (send 1 -> n))
1
;; ---
(module takt)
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

Ebenso der Name eines Controls, eines Triggers, eines Geräts und eines `Stored`:

```fuga clean value=1.5,1.5
(module haupt)
(use pult)
(if (fired? los) 0.0 (+ (control hell) (stored start)))
;; ---
(module pult)
(Control hell :default 1.0)
(Trigger los)
(Stored start :type Float :else 0.5)
```

Bringt `use` den Namen nicht, sieht ihn das Modul nicht ([[MOD-08]], [[MOD-13]]), auch nicht hinter `:from` oder über `port show`:

```fuga finding=E-NAME-07@3
(module haupt)
(use pult :only [eins])
(+ (port show hell) 1.0)
;; ---
(module pult)
(defop eins [] -> Int 1)
(Control hell :default 1.0)
```

```fuga finding=E-NAME-07@3,E-NAME-07@3,E-NAME-07@6,E-NAME-07@7,E-NAME-07@8
(module haupt)
(use pult :only [eins])
(defisland i :tick 60 :in [(hell Float :from show) (los (Events Unit) :from los)]
  :out [(n Int :init 0)]
  (send 1 -> n))
(let [a (stored start)]
  (Save start 0.5)
  (control hell))
;; ---
(module pult)
(defop eins [] -> Int 1)
(Control hell :default 1.0)
(Trigger los)
(Stored start :type Float :else 0.5)
```

Ein Ausgang einer Island heißt, wie die Island ihn nennt; dass `takt` auch ein Control `n` trägt, das `haupt` nicht sieht, ändert daran nichts:

```fuga clean value=0,1,2,2
(module haupt)
(use takt :only [zaehl])
(defisland w :tick 60 :in [(n Int :init 0 :from zaehl)] :out [(y Int :init 0)] (send n -> y))
(+ (port w y) (port zaehl n))
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(Control n :default 1.0)
```

Hinter `port` und seinesgleichen steht immer der Name einer Island oder einer Deklaration, auch neben einem `let` desselben Namens:

```fuga finding=E-NAME-07@3
(module haupt)
(use anzeige)
(let [zaehl 1] (port zaehl n))
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
;; ---
(module anzeige)
(use takt)
(defop stand [] -> Int (port zaehl n))
```

Ein eigener Ausgang, ein eigener Name eines `let` und ein Feld heißen, wie sie wollen, auch wie ein Control, das das Modul nicht sieht:

```fuga clean value=2,3,3
(module haupt)
(use pult :only [eins])
(defisland i :tick 60 :out [(hell Int :init 0)] (send 1 -> hell))
(let [hell 2] (+ hell (port i hell)))
;; ---
(module pult)
(defop eins [] -> Int 1)
(Control hell :default 1.0)
```

Definiert das Programm einen `defop`, der wie eine dieser Formen heißt, ist sein Argument ein Wert ([[DEFOP-08]]):

```fuga clean value=1
(module haupt)
(use pult)
(defop stored [(g (Fn [] Int))] -> Int (g))
(stored eins)
;; ---
(module pult)
(defop eins [] -> Int 1)
```

Auch an der zweiten Stelle eines eigenen `port` steht dann ein Wert:

```fuga clean value=3
(module haupt)
(use pult)
(defop port [(a (Fn [] Int)) (b (Fn [] Int))] -> Int (+ (a) (b)))
(port eins zwei)
;; ---
(module pult)
(defop eins [] -> Int 1)
(defop zwei [] -> Int 2)
```

Ebenso, wo ein `let` oder ein Parameter den Namen der Form bindet ([[LET-08]]):

```fuga clean value=2
(module haupt)
(use pult)
(let [n 1 stored (fn [x] (+ (x) n))] (stored eins))
;; ---
(module pult)
(defop eins [] -> Int 1)
```

```fuga clean value=2
(module haupt)
(use pult)
(let [f (fn [n stored] (stored eins))] (f 1 (fn [x] (+ (x) 1))))
;; ---
(module pult)
(defop eins [] -> Int 1)
```

```fuga clean value=2
(module haupt)
(use pult)
(defop f [(n Int) (stored (Fn [(Fn [] Int)] Int))] -> Int (stored eins))
(f 1 (fn [x] (+ (x) 1)))
;; ---
(module pult)
(defop eins [] -> Int 1)
```

Wo ein Name eines Werts steht, meint eine Island, die das Modul sieht, nichts; `E-NAME-07` ist das nicht:

```fuga clean open=library
(module haupt)
(use takt)
(+ zaehl 1)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean open=library
(module haupt)
(use takt :as t)
(+ t/zaehl 1)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

Mit Vorsatz meint der Name auch nichts Eigenes, das so heißt, und nichts aus der Bibliothek ([[MOD-21]]):

```fuga clean open=library
(module haupt)
(use takt :as t)
(let [zaehl 5] (+ t/zaehl 1))
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean open=library
(module haupt)
(use pult :as p)
(+ p/pi 1.0)
;; ---
(module pult)
(Control pi :default 1.0)
```
