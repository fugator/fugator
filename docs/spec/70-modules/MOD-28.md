---
type: rule
id: MOD-28
title: "Ein privates Enum nimmt seine Fälle mit"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`public` in [[70-modules]] nimmt die Fälle eines privaten Enums mit"
---
# MOD-28 Ein privates Enum nimmt seine Fälle mit

> Ist ein Enum privat, sind es auch seine Fälle.

N28 zu F8, Karte 8 ([[ADR-0073]]).

`(Rot)` steht hier in einem `let`; auf oberster Ebene wäre es eine Deklaration (kern 1.4):

```fuga finding=E-NAME-07@3
(module haupt)
(use farben)
(let [r (Rot)] 1)
;; ---
(module farben :private [Farbe])
(defenum Farbe (Rot) (Blau))
```
