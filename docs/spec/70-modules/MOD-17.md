---
type: rule
id: MOD-17
title: "Zwei Fälle desselben Namens in einem Modul"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-17 Zwei Fälle desselben Namens in einem Modul

> In einem Modul sind zwei Fälle desselben Namens `E-NAME-02`, auch wenn sie zu zwei Enums gehören.

N17 zu F5, Karte 5 ([[ADR-0073]]).

```fuga finding=E-NAME-02@2
(defenum OpCmd (Go) (Pause))
(defenum Betrieb (Aus) (Pause))
(match (Go) ((Go) 1) (_ 2))
```

In zwei Modulen gilt [[MOD-03]]; mit anderen Namen ergibt der `match` 1:

```fuga clean value=1
(module haupt)
(use a b)
(match (Go) ((Go) 1) (_ 2))
;; ---
(module a)
(defenum OpCmd (Go) (Pause))
;; ---
(module b)
(defenum Betrieb (Aus) (Pause))
```

## Modell

```python
@rule('MOD-17')
def case_twice(facts):
    names = type_names_of(facts)
    for k, (name, kind, enum, line) in enumerate(names):
        if kind == 'case' and any(n.text == name.text and kd == 'case' and e != enum for n, kd, e, _ in names[:k]):
            yield Finding('E-NAME-02', line, f'der Fall {name.text} steht schon in einem anderen Enum')
```
