---
type: rule
id: MOD-44
title: "Kein Modul benutzt sich selbst"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-44 Kein Modul benutzt sich selbst

> Ein Modul nennt sich selbst in keinem `use`; sonst meldet der Prüfer `E-MODUL-02`.

N49 zu P4 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@2
(module haupt)
(use haupt)
1
```

## Modell

Ein `use` eines anderen Moduls meldet nichts:

```fuga clean value=1
(module haupt)
(use fx)
(f)
;; ---
(module fx)
(defop f [] -> Int 1)
```

```python
@rule('MOD-44')
def uses_itself(facts):
    for m in facts.modules.program if facts.modules else ():
        for use in uses_of(m):
            if m.name in named(use):
                yield Finding('E-MODUL-02', use.line, f'das Modul {m.name} benutzt sich selbst')
```
