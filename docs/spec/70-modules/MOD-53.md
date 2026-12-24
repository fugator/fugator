---
type: rule
id: MOD-53
title: "Ein use mit :only und :as"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "`sight` in [[70-modules]] merkt sich unter `x`, was hinter `:only` steht (`chosen`), und `meaning` meldet jeden anderen Namen mit dem Vorsatz `x`"
---
# MOD-53 Ein use mit :only und :as

> Stehen an einem `use` `:only` und `:as` zusammen, wählt `:only` die Namen und `:as` gibt ihren Vorsatz: `(use m :only [a] :as x)` bringt nur `x/a`.

Satz N9 ([[ADR-0129]]), Karte zu [[NR-59]]. Von [[MOD-08]] gilt, was gewählt ist, von [[MOD-19]] der Vorsatz: Das `use` bringt nur, was `:only` nennt, und nichts ohne Vorsatz. [[MOD-19]] sagt „jeden öffentlichen Namen“; neben `:only` geht dieser Satz vor.

```fuga clean value=5.0
(module haupt)
(use fx :only [glow] :as f)
(f/glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

`:only` nennt `helfer` nicht ([[MOD-23]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :only [glow] :as f)
(f/helfer 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Ohne Vorsatz bringt es auch `glow` nicht ([[MOD-13]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :only [glow] :as f)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Eine Island und eine Deklaration wählt `:only` ebenso ([[MOD-14]]):

```fuga clean value=1.0
(module haupt)
(use pult :only [hell] :as p)
(control p/hell)
;; ---
(module pult)
(Control hell :default 1.0)
(Control tief :default 0.5)
```

```fuga finding=E-NAME-07@3
(module haupt)
(use pult :only [hell] :as p)
(+ (control p/hell) (control p/tief))
;; ---
(module pult)
(Control hell :default 1.0)
(Control tief :default 0.5)
```

Die Reihenfolge der beiden Angaben zählt nicht:

```fuga clean value=5.0
(module haupt)
(use fx :as f :only [glow])
(f/glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Bei einem Modul der Bibliothek gilt dasselbe ([[LIB-02]]):

```fuga clean value=2
(use core :only [max] :as c)
(c/max 1 2)
```

```fuga finding=E-NAME-07@2
(use core :only [max] :as c)
(c/min 1 2)
```

Einen Namen, den `fx` nicht trägt, meldet der Prüfer auch hier am `use` ([[MOD-09]]):

```fuga finding=E-NAME-07@2
(module haupt)
(use fx :only [weich] :as f)
1
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Nennt das `use` ein Modul, das es nicht gibt, meldet er nur das ([[MOD-52]]):

```fuga finding=E-MODUL-01@2
(module haupt)
(use fehlt :only [glow] :as f)
(f/helfer 1.0)
```
