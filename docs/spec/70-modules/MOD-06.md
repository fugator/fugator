---
type: rule
id: MOD-06
title: "use eines Moduls der Bibliothek bringt keinen Namen"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` in [[70-modules]] bringt aus einem Modul der Bibliothek ohne `:as` keinen Namen; ein Name der Bibliothek ist ohne `use` bekannt ([[73-library]])"
---
# MOD-06 use eines Moduls der Bibliothek bringt keinen Namen

> Ein `use` eines Moduls der Bibliothek bringt ohne `:as` keinen Namen dazu.

N6 zu F2, Karte 2 ([[ADR-0073]]).

`core` ist ein Modul der Bibliothek ([[LIB-01]]), und das Programm ergibt 6.0:

```fuga clean value=6.0
(module haupt)
(use core)
(* 2.0 3.0)
```
