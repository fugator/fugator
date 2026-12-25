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
    """At each definition with one of the other kind before it, but not where one of its own kind has given it the
    finding already (IFACE-39)."""
    named = sorted([(node.path, node.line, 'defop', b.name) for node, b in facts.notes.get('defop-names', [])]
                   + [(m.path, m.line, 'Methode', m.items[0].text) for m in methods_of(facts)])
    for k, (_, line, kind, name) in enumerate(named):
        before = {kd for _, _, kd, n in named[:k] if n == name}
        if before and kind not in before:
            yield Finding('E-NAME-02', line, f"'{name}' ist ein defop und eine Methode")
```
