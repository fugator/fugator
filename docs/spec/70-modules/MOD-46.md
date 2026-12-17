---
type: rule
id: MOD-46
title: "Ein Modul, das es nicht gibt"
status: decided
decisions:
  - "[[ADR-0073]]"
---
# MOD-46 Ein Modul, das es nicht gibt

> Nennt ein `use` ein Modul, das es nicht gibt, meldet der Prüfer `E-MODUL-01` am `use`.

N51 zu P4 ([[ADR-0073]]).

Ob ein Modul fehlt oder zur Bibliothek gehört, weiß der Prüfer erst, wenn NM die Module der Bibliothek nennt; bis dahin hält das Modell am Kasten `library-modules` in [[70-modules]] an. Dann wird es `E-MODUL-01` in Zeile 2:

```fuga clean open=library-modules
(module haupt)
(use fehlt)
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
                if not any(u.name == name for u in program):
                    leave_open(facts, 'library-modules', f'(use {name}) in Zeile {use.line}')
    return []
```
