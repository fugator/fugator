---
type: rule
id: MOD-43
title: "Ein Modul höchstens einmal in den use"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-43 Ein Modul höchstens einmal in den use

> Ein Modul nennt ein anderes in seinen `use` höchstens einmal; sonst meldet der Prüfer `E-MODUL-02`.

N48 zu P4 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@3
(module haupt)
(use fx)
(use fx)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```fuga finding=E-MODUL-02@2
(module haupt)
(use fx fx)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

## Modell

Ein `use` von `fx` meldet nichts:

```fuga clean value=5.0
(module haupt)
(use fx)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```python
@rule('MOD-43')
def used_twice(facts):
    for m in facts.modules.program if facts.modules else ():
        seen = []
        for use in uses_of(m):
            if any(n in seen for n in named(use)) or len(set(named(use))) < len(named(use)):
                yield Finding('E-MODUL-02', use.line, 'ein Modul steht zweimal in den use')
            seen += named(use)
```
