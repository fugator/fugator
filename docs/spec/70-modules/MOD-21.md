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

Auch in dem Wert eines Felds, das `in` heißt wie die Eingänge einer Island; was dort in Klammern steht, ist ein Aufruf:

```fuga clean value=1.25
(module haupt)
(use pult :as p)
(defrecord Mischung (in (List Float)))
(let [m (Mischung :in [(control p/hell)])
      n (with m :in [(control p/hell) 0.25])]
  (+ (sum m.in) (sum n.in)))
;; ---
(module pult)
(Control hell :default 0.5)
```

Nennt `:as` ein Modul der Bibliothek ([[LIB-01]]), meint `c/max` den Namen `max` von `core` ([[LIB-02]]); welches Modul einen Namen hält, den kein Satz nennt, wie `glow`, sagt erst die Bibliothek, und dort hält das Modell an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(module haupt)
(use core :as c)
(c/glow 1.0)
```

Auch eine Island, nach `port` und nach `:from` ([[MOD-14]]):

```fuga clean value=0,1,1,1
(module haupt)
(use takt :as t)
(port t/zaehl n)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

Ein Eingang, der die Island über ihren Vorsatz liest; vor der ersten Nachricht gilt sein `:init` ([[PORT-20]]):

```fuga clean value=5,5,1,1
(module haupt)
(use takt :as t)
(defisland w :tick 60 :in [(n Int :from t/zaehl :init 5)] :out [(y Int :init 5)] (send n -> y))
(port w y)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

Ebenso eine Deklaration: ein Control, ein Trigger, ein Gerät, ein `Stored`:

```fuga clean value=1.5,1.5
(module haupt)
(use pult :as p)
(if (fired? p/los) 0.0 (+ (control p/hell) (stored p/start)))
;; ---
(module pult)
(Control hell :default 1.0)
(Trigger los)
(Stored start :type Float :else 0.5)
```

`(port show p/hell)` liest dasselbe Control ([[PORT-04]]):

```fuga clean value=2.0,2.0
(module haupt)
(use pult :as p)
(+ (port show p/hell) 1.0)
;; ---
(module pult)
(Control hell :default 1.0)
```

```fuga clean value=0,1,2
(module haupt)
(use pult :as p)
(let [v (+ (stored p/n) 1)]
  (Save p/n v)
  (stored p/n))
;; ---
(module pult)
(Stored n :type Int :else 0)
```

Ohne den Vorsatz sieht das Modul sie nicht ([[MOD-19]], [[MOD-13]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use pult :as p)
(+ (control hell) (control p/hell))
;; ---
(module pult)
(Control hell :default 1.0)
```
