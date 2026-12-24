---
type: rule
id: MOD-37
title: "Was hinter dem Namen eines Moduls steht"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-37 Was hinter dem Namen eines Moduls steht

> Hinter seinem Namen kennt `module` nur `:private` mit einem Vektor von Namen; sonst meldet der Prüfer `E-MODUL-02`.

N42 zu P3 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@1
(module haupt :farbe 1)
1
```

```fuga finding=E-MODUL-02@1
(module haupt :private helfer)
(defop helfer [] -> Int 1)
(helfer)
```

```fuga finding=E-MODUL-02@1
(module haupt :private)
1
```

Eine Definition, die in den Klammern von `module` steht, liest der Prüfer nicht; was ihr Name meint, ist wie ein Loch ([[FIND-12]]):

```fuga finding=E-MODUL-02@1
(module haupt (defop helfer [] -> 1))
(helfer)
```

## Modell

`:private` mit einem Vektor von Namen meldet nichts:

```fuga clean value=1
(module haupt :private [f])
(defop f [] -> Int 1)
(f)
```

```python
def names_vector(value):
    return isinstance(value, Seq) and value.open == '[' and all(is_name(x) for x in value.items)


@rule('MOD-37')
def module_options(facts):
    for m in facts.modules.program if facts.modules else ():
        for form in [t for t in [head_of(m)] if t is not None]:
            pairs = options_of(form, 2)
            if pairs is None or any(k != ':private' or not names_vector(v) for k, v in pairs):
                yield Finding('E-MODUL-02', form.line, 'hinter dem Namen kennt module nur :private [namen …]')
```
