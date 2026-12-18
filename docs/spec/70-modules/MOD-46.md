---
type: rule
id: MOD-46
title: "Ein Modul, das es nicht gibt"
status: decided
diagnostic: E-MODUL-01
decisions:
  - "[[ADR-0073]]"
  - "[[ADR-0088]]"
---
# MOD-46 Ein Modul, das es nicht gibt

> Nennt ein `use` ein Modul, das es nicht gibt, meldet der Prüfer `E-MODUL-01` am `use`.

N51 zu P4 ([[ADR-0073]]).

Welche Module zur Bibliothek gehören, sagt [[LIB-01]]; `fehlt` ist keines, und es ist `E-MODUL-01` in Zeile 2:

```fuga finding=E-MODUL-01@2
(module haupt)
(use fehlt)
1
```

`core` ist ein Modul der Bibliothek, und das `use` ist ohne Befund:

```fuga clean value=1
(module haupt)
(use core)
1
```

## Modell

```python
@rule('MOD-46')
def module_missing(facts):
    program = facts.modules.program if facts.modules else []
    for m in program:
        for use in uses_of(m):
            for name in named(use):
                if not any(u.name == name for u in program) and name not in LIBRARY_MODULES:
                    yield Finding('E-MODUL-01', use.line, f'das Modul {name} gibt es nicht')
```
