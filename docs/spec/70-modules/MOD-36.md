---
type: rule
id: MOD-36
title: "Der Name eines Moduls"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-36 Der Name eines Moduls

> Der Name eines Moduls besteht aus Teilen, die durch Punkte getrennt sind, und jeder Teil ist ein Name, der mit einem Kleinbuchstaben beginnt und kein `/` enthält; sonst meldet der Prüfer `E-MODUL-02`.

N41 zu P3 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@1
(module Haupt)
1
```

```fuga finding=E-MODUL-02@1
(module a/b)
1
```

```fuga finding=E-MODUL-02@1
(module)
1
```

Gemeldet wird nur der Name des Moduls, nicht, was es definiert:

```fuga finding=E-MODUL-02@4
(use fx/licht)
(hell 2)
;; ---
(module fx/licht)
(defop hell [(x Int)] -> Int x)
```

```fuga finding=E-MODUL-02@5
(use 0)
(defop hell [(x Int)] -> Int x)
(hell 2)
;; ---
(module 0)
(defop hell [(x Int)] -> Int x)
```

So heißen die Module des Korpus:

```fuga clean value=1
(module abend.szenen.malen)
1
```

Nur der erste Buchstabe eines Teils muss klein sein:

```fuga clean value=1
(module abend.fX)
1
```

## Modell

```python
def module_path(word):
    """Parts divided by points, each a name with a small letter first and no / (MOD-36)."""
    return isinstance(word, Atom) and all(small(part) and '/' not in part and is_name(Atom(part, word.line))
                                          for part in word.text.split('.'))


@rule('MOD-36')
def module_misnamed(facts):
    for m in facts.modules.program if facts.modules else ():
        for form in [t for t in [head_of(m)] if t is not None]:
            if len(form.items) < 2 or not module_path(form.items[1]):
                yield Finding('E-MODUL-02', form.line, 'der Name des Moduls ist kein Pfad aus Namen mit Kleinbuchstaben')
```
