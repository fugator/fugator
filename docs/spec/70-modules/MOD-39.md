---
type: rule
id: MOD-39
title: "Eine Angabe steht einmal"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-39 Eine Angabe steht einmal

> Eine Angabe an `module` oder `use` steht höchstens einmal; sonst meldet der Prüfer `E-MODUL-02`.

N44 zu P3 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@1
(module fx :private [helfer] :private [glow])
(defop helfer [] -> Int 1)
(defop glow [] -> Int 2)
(glow)
```

```fuga finding=E-MODUL-02@2
(module haupt)
(use fx :only [glow] :only [helfer])
1
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

## Modell

Beide Namen in einem `:private` melden nichts:

```fuga clean value=2
(module fx :private [helfer glow])
(defop helfer [] -> Int 1)
(defop glow [] -> Int 2)
(glow)
```

```python
@rule('MOD-39')
def option_twice(facts):
    for m in facts.modules.program if facts.modules else ():
        for form in [t for t in m.forms if is_form(t, 'module')][:1] + uses_of(m):
            keys = [k for k, v in options_of(form, 2 if is_form(form, 'module') else 1 + len(named(form))) or ()]
            if len(set(keys)) < len(keys):
                yield Finding('E-MODUL-02', form.line, 'eine Angabe steht zweimal')
```
