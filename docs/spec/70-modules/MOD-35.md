---
type: rule
id: MOD-35
title: "module steht einmal"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-35 module steht einmal

> Ein zweites `(module …)` in einem Modul meldet der Prüfer mit `E-MODUL-02`.

N40 zu P3 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@2
(module haupt)
(module zwei)
1
```

## Modell

Ein `(module …)` allein meldet nichts:

```fuga clean value=1
(module haupt)
1
```

Nur das erste `(module …)` gibt dem Modul Namen und `:private`; am zweiten meldet der Prüfer nur, dass es das zweite ist:

```fuga finding=E-MODUL-02@2
(module haupt)
(module Zwei :x [a a] :x [b])
1
```

```python
@rule('MOD-35')
def module_twice(facts):
    for m in facts.modules.program if facts.modules else ():
        for form in [t for t in m.forms if is_form(t, 'module')][1:]:
            yield Finding('E-MODUL-02', form.line, 'ein zweites (module …) im Modul')
```
