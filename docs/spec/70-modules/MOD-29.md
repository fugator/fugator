---
type: rule
id: MOD-29
title: "Ein privates Interface nimmt seine Methoden mit"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`public` in [[70-modules]] nimmt die Methoden eines privaten Interfaces mit"
---
# MOD-29 Ein privates Interface nimmt seine Methoden mit

> Ist ein Interface privat, sind es auch seine Methoden.

N29 zu F8, Karte 8 ([[ADR-0073]]).

`Groesse` und `groesse` sieht das Wurzelmodul nicht, in Zeile 4 und in Zeile 5:

```fuga finding=E-NAME-07@4,E-NAME-07@5
(module haupt)
(use masse)
(defrecord Q (x Float))
(instance Groesse Q (groesse [a] a.x))
(groesse (Q :x 0.5))
;; ---
(module masse :private [Groesse])
(definterface Groesse [t] (groesse [(a t)] -> Float))
```

Ohne `:private` ergibt es 0.5:

```fuga clean value=0.5
(module haupt)
(use masse)
(defrecord Q (x Float))
(instance Groesse Q (groesse [a] a.x))
(groesse (Q :x 0.5))
;; ---
(module masse)
(definterface Groesse [t] (groesse [(a t)] -> Float))
```
