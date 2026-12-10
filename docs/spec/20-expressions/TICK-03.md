---
type: rule
id: TICK-03
title: "Definitionen gehören nicht zu main"
status: proposed
decisions:
  - "[[ADR-0023]]"
---
# TICK-03 Definitionen gehören nicht zu `main`

> Eine Definition auf oberster Ebene des Wurzelmoduls gehört nicht zu den Ausdrücken, die die Island `main` bilden.

Definitionen sind die Formen der Zeile „Definitionen“ in der Tabelle der Kernformen (kern 1.1): `module`, `use`, `defop`, `defrecord`, `defenum`, `definterface`, `instance` und `defisland` ([[ADR-0023]]). Rechnen kann das Modell von ihnen nur `defop` ([[52-defop]]); jede andere ist für den Prüfer ein Operator, den er nicht kennt (Kasten `library`).

Hier hat `main` genau einen Ausdruck, `(verdoppeln 21)`, und ergibt in jedem Tick 42:

```fuga clean value=42,42
(defop verdoppeln [(x Int)] -> Int (* x 2))
(verdoppeln 21)
```

```fuga clean value=1
(defop f [(x Int)] -> Int x)
(f 1)
```

Wer die Definition zu den Ausdrücken zählte, fände zwei, und der vordere wäre eine Wirkung ([[LET-05]]). Zwei Ausdrücke neben einer Definition sind dagegen zwei; Wirkungen kennt das Modell nicht (Kasten `effects` in [[30-names]]):

```fuga open=effects
(defop f [(x Int)] -> Int x)
(f 1)
(f 2)
```

Steht auf oberster Ebene kein Ausdruck, hat `main` keinen. Was es dann rechnet, fragt [[NR-33]], und dort hält das Modell an.

## Modell

```python
DEFINITIONS = ('module', 'use', 'defop', 'defrecord', 'defenum', 'definterface', 'instance', 'defisland')   # kern 1.1


def expressions(trees):
    """The forms on the top level that form the island main: all but the definitions."""
    return [tree for tree in trees if not (is_call(tree) and tree.items[0].text in DEFINITIONS)]


@rule('TICK-03')
def without_expression(facts):
    """Where the model stops: a top level without any expression (NR-33)."""
    if not expressions(facts.top):
        open_question('NR-33', 'auf oberster Ebene steht kein Ausdruck')
    return []
```
