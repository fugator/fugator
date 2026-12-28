---
type: rule
id: MOD-03
title: "E-NAME-02 nur in einem Modul"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`in_program` in [[70-modules]]: Zwei Definitionen in zwei Modulen tragen verschiedene Nummern, also sind es für [[DEFOP-11]], [[REC-14]] und [[IFACE-13]] zwei Namen"
---
# MOD-03 E-NAME-02 nur in einem Modul

> Was [[DEFOP-11]], [[REC-14]] und [[IFACE-13]] mit `E-NAME-02` melden, melden sie nur für zwei Definitionen in einem Modul.

N3 zu F1, Karte 1 ([[ADR-0073]]).

`fx` und `licht` definieren beide `glow`; das ist kein Fehler. Das Wurzelmodul ruft `helfer`, den nur `fx` hat:

```fuga clean value=10.0
(module haupt)
(use fx licht)
(helfer 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

Zwei `defop` desselben Namens in einem Modul bleiben `E-NAME-02` ([[DEFOP-11]]):

```fuga finding=E-NAME-02@8
(module haupt)
(use fx)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
(defop helfer [(x Float)] -> Float x)
```

Ein eigenes Rechenzeichen ist kein Name; legen zwei Module es für dieselben Typen fest, ist das `E-NAME-02` an beiden ([[SIGN-03]]).
