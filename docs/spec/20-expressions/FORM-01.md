---
type: rule
id: FORM-01
title: "Schreibweise"
status: interpretation
source: "kern 2 (dort stehen die Schreibweisen; dass alles andere ein Fehler ist, steht nicht da)"
diagnostic: E-FORM-03
---
# FORM-01 Schreibweise

> Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist ein Fehler.

Die Meldung `E-FORM-03` ist neu; im Fehlerkorpus steht sie noch nicht.

```fuga finding=E-FORM-03@2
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
