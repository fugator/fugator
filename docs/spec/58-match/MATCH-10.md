---
type: rule
id: MATCH-10
title: "Ein Name zweimal in einem Muster"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0063]]"
---
# MATCH-10 Ein Name zweimal in einem Muster

> Ein Name zweimal in einem Muster ist `E-NAME-02`.

N18 zu P12 ([[ADR-0063]]), wie im `let` ([[LET-02]]) und im `fn` ([[FN-07]]). [[MATCH-02]] sagt: „Ein Name bindet den Wert an seiner Stelle“; zwei Stellen mit demselben Namen bänden zwei Werte an einen Namen:

```fuga finding=E-NAME-02@2
(defenum Paar (P (a Float) (b Float)))
(match (P 1.0 2.0) ((P x x) x))
```

Mit zwei Namen ist der Wert 3.0:

```fuga clean value=3.0
(defenum Paar (P (a Float) (b Float)))
(match (P 1.0 2.0) ((P x y) (+ x y)))
```

Jeder weitere Gebrauch desselben Namens bekommt seinen Befund, in seiner Zeile ([[FIND-07]]):

```fuga finding=E-NAME-02@4,E-NAME-02@5
(defenum E (A Int Int Int) (B))
(match (A 1 2 3)
  ((A a
      a
      a) 1)
  (_ 2))
```

## Modell

```python
@rule('MATCH-10')
def pattern_names_twice(facts):
    for name in facts.notes.get('pattern-twice', []):
        yield Finding('E-NAME-02', name.line, f'{name.text} steht zweimal im Muster')
```
