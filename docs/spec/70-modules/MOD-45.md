---
type: rule
id: MOD-45
title: ":only und :as an einem use mit einem Modul"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-45 :only und :as an einem use mit einem Modul

> `:only` und `:as` stehen nur an einem `use` mit genau einem Modul; sonst meldet der Prüfer `E-MODUL-02`.

N50 zu P4 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@2
(module haupt)
(use fx licht :as l)
1
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

```fuga finding=E-MODUL-02@2
(module haupt)
(use :only [glow])
1
```

## Modell

Zwei `use`, das zweite mit `:as`, melden nichts:

```fuga clean value=6.5
(module haupt)
(use fx)
(use licht :as l)
(+ (glow 1.0) (l/glow 1.0))
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

```python
@rule('MOD-45')
def options_of_many(facts):
    for m in facts.modules.program if facts.modules else ():
        for use in uses_of(m):
            if len(named(use)) != 1 and any(is_keyword(x) for x in use.items):
                yield Finding('E-MODUL-02', use.line, ':only und :as nur an einem use mit einem Modul')
```
