---
type: rule
id: MOD-40
title: "Ein Name steht einmal im Vektor"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-40 Ein Name steht einmal im Vektor

> Im Vektor einer Angabe steht jeder Name höchstens einmal; sonst meldet der Prüfer `E-MODUL-02`.

N45 zu P3 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@1
(module fx :private [helfer helfer])
(defop helfer [] -> Int 1)
(helfer)
```

```fuga finding=E-MODUL-02@2
(module haupt)
(use fx :only [glow glow])
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

## Modell

Jeder Name einmal meldet nichts:

```fuga clean value=1
(module fx :private [helfer])
(defop helfer [] -> Int 1)
(helfer)
```

```python
@rule('MOD-40')
def name_twice(facts):
    for m in facts.modules.program if facts.modules else ():
        for form in [t for t in m.forms if is_form(t, 'module')][:1] + uses_of(m):
            for k, v in options_of(form, 2 if is_form(form, 'module') else 1 + len(named(form))) or ():
                words = [text_of(x) for x in v.items] if isinstance(v, Seq) else []
                if len(set(words)) < len(words):
                    yield Finding('E-MODUL-02', form.line, f'ein Name steht zweimal hinter {k}')
```
