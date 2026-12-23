---
type: rule
id: MOD-07
title: "use bringt die öffentlichen Namen ohne Vorsatz"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`sight` und `public` in [[70-modules]]"
---
# MOD-07 use bringt die öffentlichen Namen ohne Vorsatz

> `(use m)` bringt jeden öffentlichen Namen von `m` ohne Vorsatz in das Modul.

N7 zu F3, Karte 3 ([[ADR-0073]]).

```fuga clean value=5.0
(module haupt)
(use fx)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Auch `helfer`, den `glow` ruft:

```fuga clean value=10.0
(module haupt)
(use fx)
(helfer 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Ein eigenes Rechenzeichen ist kein Name; `use` bringt es nicht, und es gilt auch ohne `use` ([[SIGN-02]], [[SIGN-04]]).
