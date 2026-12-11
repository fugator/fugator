---
type: rule
id: FORM-01
title: "Schreibweise"
status: decided
decisions:
  - "[[ADR-0014]]"
diagnostic: E-FORM-03
---
# FORM-01 Schreibweise

> Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist ein Fehler.

Die Meldung `E-FORM-03` ist neu; im Fehlerkorpus steht sie noch nicht.

```fuga finding=E-FORM-03@2,E-TYP-08@1
(+ 1 2)
(let a 1)
```

```fuga clean
(let [a 1] a)
```

## Modell

```python
@rule('FORM-01')
def malformed_form(facts):
    for line, text in facts.malformed:
        yield Finding('E-FORM-03', line, text)
```
