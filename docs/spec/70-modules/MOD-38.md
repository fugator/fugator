---
type: rule
id: MOD-38
title: "Was hinter den Modulen eines use steht"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-38 Was hinter den Modulen eines use steht

> Hinter seinen Modulen kennt `use` nur `:only` mit einem Vektor von Namen und `:as` mit einem Namen, der mit einem Kleinbuchstaben beginnt und weder Punkt noch `/` enthält; sonst meldet der Prüfer `E-MODUL-02`.

N43 zu P3 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@2
(module haupt)
(use fx :as F)
1
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```fuga finding=E-MODUL-02@2
(module haupt)
(use fx :ohne [glow])
1
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```fuga finding=E-MODUL-02@2
(module haupt)
(use fx :only glow)
1
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```fuga finding=E-MODUL-02@2
(module haupt)
(use fx :as)
1
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

## Modell

`:as` mit einem kleingeschriebenen Namen meldet nichts:

```fuga clean value=5.0
(module haupt)
(use fx :as f)
(f/glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Nur der erste Buchstabe von `:as` muss klein sein:

```fuga clean value=5.0
(module haupt)
(use fx :as fX)
(fX/glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Auch ein `/` am Ende ist kein Name ohne `/`:

```fuga finding=E-MODUL-02@2
(module haupt)
(use fx :as f/)
1
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```python
@rule('MOD-38')
def use_options(facts):
    for m in facts.modules.program if facts.modules else ():
        for use in uses_of(m):
            pairs = options_of(use, 1 + len(named(use)))
            if pairs is None or any(not (k == ':only' and names_vector(v) or k == ':as' and is_name(v) and v.text[:1].islower()
                                         and not set('./') & set(v.text)) for k, v in pairs):
                yield Finding('E-MODUL-02', use.line, 'hinter den Modulen kennt use nur :only [namen …] und :as name')
```
