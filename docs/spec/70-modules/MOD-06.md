---
type: rule
id: MOD-06
title: "use eines Moduls der Bibliothek bringt keinen Namen"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` in [[70-modules]] bringt aus einem Modul, das nicht im Programm steht, keinen Namen; am `use` hält das Modell am Kasten `library-modules` an ([[MOD-46]])"
---
# MOD-06 use eines Moduls der Bibliothek bringt keinen Namen

> Ein `use` eines Moduls der Bibliothek bringt ohne `:as` keinen Namen dazu.

N6 zu F2, Karte 2 ([[ADR-0073]]).

Welche Module die Bibliothek hat, kennt das Modell nicht; an `(use core)` hält es an (Kasten `library-modules` in [[70-modules]]). Sobald NM sie nennt, ergibt das Programm 6.0:

```fuga clean open=library-modules
(module haupt)
(use core)
(* 2.0 3.0)
```
