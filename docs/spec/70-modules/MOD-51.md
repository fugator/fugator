---
type: rule
id: MOD-51
title: "Ein Pfad unter module und use"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`renamed` in [[70-modules]] lässt `module` und `use` unberührt"
---
# MOD-51 Ein Pfad unter module und use

> Unter `module` und `use` ist ein Feldpfad der Name eines Moduls und verweist auf keinen Namen.

N56 zu P10 ([[ADR-0073]]).

`a.b` zeigt nicht auf den Namen `a` ([[LET-07]]):

```fuga clean value=1
(module a.b)
(let [a 1] a)
```

```fuga clean value=1.0
(module haupt)
(use lib.fx)
(f)
;; ---
(module lib.fx)
(defop f [] -> Float 1.0)
```
