---
type: rule
id: MOD-41
title: "Zwei Module desselben Namens"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-41 Zwei Module desselben Namens

> Zwei Module desselben Namens in einem Programm meldet der Prüfer mit `E-NAME-02`, an beiden.

N46 zu P3 ([[ADR-0073]]).

```fuga finding=E-NAME-02@5,E-NAME-02@8
(module haupt)
(use fx)
1
;; ---
(module fx)
(defop f [] -> Int 1)
;; ---
(module fx)
(defop g [] -> Int 2)
```

## Modell

Ein Modul `fx` meldet nichts:

```fuga clean value=1
(module haupt)
(use fx)
(f)
;; ---
(module fx)
(defop f [] -> Int 1)
```

```python
@rule('MOD-41')
def module_named_twice(facts):
    program = facts.modules.program if facts.modules else []
    for m in program:
        if m.name is not None and any(u is not m and u.name == m.name for u in program):
            yield Finding('E-NAME-02', next(t for t in m.forms if is_form(t, 'module')).line, f'zwei Module heißen {m.name}')
```
