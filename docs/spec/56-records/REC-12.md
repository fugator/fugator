---
type: rule
id: REC-12
title: "Typen nur auf oberster Ebene"
status: decided
diagnostic: E-FORM-04
decisions:
  - "[[ADR-0063]]"
---
# REC-12 Typen nur auf oberster Ebene

> `defrecord`, `defenum`, `definterface`, `instance` und `derive` stehen nur auf oberster Ebene; anderswo ist es `E-FORM-04`.

N15 zu P10 ([[ADR-0063]]), wie für `defop` ([[DEFOP-06]], [[ADR-0024]]). Im Körper eines `let`:

```fuga finding=E-FORM-04@2
(let [a 1]
  (defrecord P (x Float)))
```

Ebenso ein Enum im Zweig eines `if`:

```fuga finding=E-FORM-04@2
(if true
  (defenum Modus (Ruhe) (Wild))
  1)
```

Ebenso ein Interface, eine Instanz und ein `derive` ([[59-interfaces]]):

```fuga finding=E-FORM-04@2
(let [a 1]
  (definterface Mischen [t] (mischen [(a t) (b t)] -> t)))
```

```fuga finding=E-FORM-04@2
(let [a 1]
  (instance Mischen Float (mischen [a b] a)))
```

```fuga finding=E-FORM-04@3
(defrecord Dot (x Float))
(let [a 1]
  (derive Eq Dot))
```

Was unter einer solchen Definition steht, liest der Prüfer nicht. Auf oberster Ebene ist dieselbe Definition gültig:

```fuga clean
(defrecord P (x Float))
```

## Modell

```python
@rule('REC-12')
def type_definition_elsewhere(facts):
    """A definition of a type stands on the top level only (N15)."""
    for node in facts.notes.get('nested-definitions', []):
        yield Finding('E-FORM-04', node.line, f'{node.items[0].text} steht nur auf oberster Ebene')
```
