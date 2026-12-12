---
type: rule
id: ISLAND-17
title: "defisland nur auf oberster Ebene"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-04
---
# ISLAND-17 `defisland` nur auf oberster Ebene

> `defisland` steht nur auf oberster Ebene; sonst meldet der Prüfer `E-FORM-04`.

Aus P1 ([[ADR-0056]]), Satz N26, wie `defop` ([[DEFOP-06]]). Eine Island ist eine Definition und gehört nicht zu `main` ([[TICK-03]]).

```fuga finding=E-FORM-04@1
(let [x 1] (defisland a :tick 60 :out [(n Int :init 0)] (send x -> n)))
```

Auf oberster Ebene ist sie gültig:

```fuga clean value=0,1,1
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port a n)
```

## Modell

Der Prüfer liest von einem `defisland`, das nicht auf oberster Ebene steht, nichts weiter.

```python
@rule('ISLAND-17')
def island_elsewhere(facts):
    for node in facts.notes.get('nested-islands', []):
        yield Finding('E-FORM-04', node.line, 'ein defisland steht nur auf oberster Ebene')
```
