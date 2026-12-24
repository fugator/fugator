---
type: rule
id: MOD-11
title: "Ein Name aus use verdeckt Eingebautes und Bibliothek"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`meaning` in [[70-modules]] fragt nach den Namen, die `use` bringt, bevor es nach `given` fragt"
---
# MOD-11 Ein Name aus use verdeckt Eingebautes und Bibliothek

> Ein Name, den `use` aus einem Modul des Projekts bringt, verdeckt einen gleichen eingebauten Namen oder einen Namen der Bibliothek.

N11 zu F3, Karte 3 ([[ADR-0073]]).

`sum` aus `stat` gibt immer 0:

```fuga clean value=0
(module haupt)
(use stat)
(sum [1 2 3])
;; ---
(module stat)
(defop sum [(xs (List Int))] -> Int 0)
```

Ein eigenes Rechenzeichen ist kein Name; das eines anderen Moduls verdeckt das eingebaute nicht ([[SIGN-02]]).
