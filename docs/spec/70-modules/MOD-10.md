---
type: rule
id: MOD-10
title: "Das Eigene verdeckt, was use bringt"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` und `meaning` in [[70-modules]] fragen zuerst nach den eigenen Namen des Moduls"
---
# MOD-10 Das Eigene verdeckt, was use bringt

> Ein eigener `defop`, Record, Enum, Fall, ein eigenes Interface oder eine eigene Methode verdeckt im ganzen Modul einen gleichen Namen, den `use` bringt.

N10 zu F3, Karte 3 ([[ADR-0073]]).

`fx` und `licht` bringen beide `glow`; der eigene verdeckt beide, und es gibt keinen Befund nach [[MOD-12]]:

```fuga clean value=1.0
(module haupt)
(use fx licht)
(defop glow [(x Float)] -> Float x)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

Ein eigenes Rechenzeichen ist kein Name und verdeckt nichts, was `use` bringt ([[SIGN-02]]).
