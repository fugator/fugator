---
type: rule
id: MOD-34
title: "module steht zuerst"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-34 module steht zuerst

> Steht `(module …)` in einem Modul, ist es seine erste Form; sonst meldet der Prüfer `E-MODUL-02`.

N39 zu P3 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@2
(use fx)
(module haupt)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

## Modell

Steht `(module …)` zuerst, meldet der Prüfer nichts:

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
@rule('MOD-34')
def module_not_first(facts):
    for m in facts.modules.program if facts.modules else ():
        k = next((k for k, t in enumerate(m.forms) if is_form(t, 'module')), 0)
        if k:
            yield Finding('E-MODUL-02', m.forms[k].line, '(module …) ist nicht die erste Form des Moduls')
```
