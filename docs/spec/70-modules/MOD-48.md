---
type: rule
id: MOD-48
title: "use reicht nichts weiter"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`carried` und `public` in [[70-modules]] zählen nur, was das Modul selbst auf oberster Ebene definiert; an einer Deklaration hält das Modell am Kasten `library` an"
---
# MOD-48 use reicht nichts weiter

> `use` bringt nur Namen, die das benutzte Modul selbst auf oberster Ebene definiert oder deklariert.

N53 zu P6 ([[ADR-0073]]).

`mitte` reicht den `sum` aus `stat` nicht weiter:

```fuga clean value=6
(module haupt)
(use mitte)
(sum [1 2 3])
;; ---
(module stat)
(defop sum [(xs (List Int))] -> Int 0)
;; ---
(module mitte)
(use stat)
(defop drei [] -> Int (sum [1 1 1]))
```
