---
type: rule
id: MOD-05
title: "Jedes Modul sieht Kern, Eingebautes und Bibliothek"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`given` in [[70-modules]]"
---
# MOD-05 Jedes Modul sieht Kern, Eingebautes und Bibliothek

> Jedes Modul sieht ohne `use` die Kernformen, die Köpfe der Umschreibungen, jeden eingebauten Namen und jeden Namen der Bibliothek.

N5 zu F2, Karte 2 ([[ADR-0073]]).

Die Operatoren gehören der Bibliothek ([[20-expressions]]); das Wurzelmodul sieht `*` ohne `use`:

```fuga clean value=6.0
(module haupt)
(* 2.0 3.0)
```

`sum` ist eingebaut (kern 1.3):

```fuga clean value=6
(module haupt)
(sum [1 2 3])
```

`fx` rechnet mit `*`, ohne ein `use`:

```fuga clean value=5.0
(module haupt)
(use fx)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```
