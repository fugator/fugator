---
type: rule
id: IFACE-13
title: "Ein `defop` und eine Methode desselben Namens"
status: decided
decisions:
  - "[[ADR-0063]]"
---
# IFACE-13 Ein `defop` und eine Methode desselben Namens

> Ein `defop` und eine Methode desselben Namens sind `E-NAME-02`.

N22 zu P8 ([[ADR-0063]]). ADR-0040 sagt es nur von zwei `defop`; ein Aufruf sieht gleich aus, ob er einen `defop` oder eine Methode nennt. Der Befund steht beim späteren der beiden:

```fuga finding=E-NAME-02@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(defop mischen [(x Float)] -> Float x)
```

```fuga finding=E-NAME-02@2
(defop mischen [(x Float)] -> Float x)
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
```

Ein eigenes Rechenzeichen und eine Methode heißen nie gleich, denn eine Methode heißt nicht wie ein Rechenzeichen ([[IFACE-33]]).

## Modell

```python
@rule('IFACE-13')
def defop_and_method(facts):
    for node, b in facts.notes.get('defop-names', []):
        for method in methods_of(facts):
            if method.items[0].text == b.name:
                yield Finding('E-NAME-02', max(method.line, node.line), f"'{b.name}' ist ein defop und eine Methode")
```
