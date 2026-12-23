---
type: rule
id: MOD-09
title: "Ein Name hinter :only, den das Modul nicht öffentlich trägt"
status: decided
diagnostic: E-NAME-07
decisions:
  - "[[ADR-0073]]"
---
# MOD-09 Ein Name hinter :only, den das Modul nicht öffentlich trägt

> Steht hinter `:only` ein Name, den `m` nicht öffentlich trägt, meldet der Prüfer `E-NAME-07`.

N9 zu F3, Karte 3 ([[ADR-0073]]).

`fx` hat keinen Namen `weich`; der Befund steht am `use`:

```fuga finding=E-NAME-07@2
(module haupt)
(use fx :only [weich])
1
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

`helfer` ist privat in `fx` ([[MOD-26]]):

```fuga finding=E-NAME-07@2
(module haupt)
(use fx :only [helfer])
1
;; ---
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

## Modell

Ein Name hinter `:only`, den `fx` öffentlich trägt, meldet nichts:

```fuga clean value=5.0
(module haupt)
(use fx :only [glow])
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```python
@rule('MOD-09')
def only_unknown(facts):
    for m in facts.modules.program if facts.modules else ():
        for use in uses_of(m) if m not in facts.modules.outside else ():     # MOD-52, NR-59
            pairs = dict(options_of(use, 1 + len(named(use))) or ())
            found = [u for u in facts.modules.program if named(use) == [u.name]]
            only = pairs.get(':only')
            if found and isinstance(only, Seq) and any(text_of(x) not in {*public(found[0]), *public(found[0], True)} for x in only.items):
                yield Finding('E-NAME-07', use.line, f'{found[0].name} trägt nicht jeden Namen hinter :only öffentlich')
```
