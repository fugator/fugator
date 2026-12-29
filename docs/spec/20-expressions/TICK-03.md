---
type: rule
id: TICK-03
title: "Definitionen gehören nicht zu main"
status: decided
decisions:
  - "[[ADR-0023]]"
---
# TICK-03 Definitionen gehören nicht zu `main`

> Eine Definition auf oberster Ebene des Wurzelmoduls gehört nicht zu den Ausdrücken, die die Island `main` bilden.

Definitionen sind die Formen der Zeile „Definitionen“ in der Tabelle der Kernformen (kern 1.1): `module`, `use`, `defop`, `defrecord`, `defenum`, `definterface`, `instance` und `defisland` ([[ADR-0023]]). Dazu kommt `derive`, denn es ist eine Umschreibung auf `instance` ([[IFACE-07]]). Das Modell kennt von ihnen `defop` ([[52-defop]]), `defrecord` und `defenum` ([[56-records]]), `definterface`, `instance` und `derive` ([[59-interfaces]]); `module`, `use` und `defisland` sind für den Prüfer Formen, die er nicht kennt (Kasten `library`).

Hier hat `main` genau einen Ausdruck, `(verdoppeln 21)`, und ergibt in jedem Tick 42:

```fuga clean value=42,42
(defop verdoppeln [(x Int)] -> Int (* x 2))
(verdoppeln 21)
```

```fuga clean value=1
(defop f [(x Int)] -> Int x)
(f 1)
```

Wer die Definition zu den Ausdrücken zählte, fände zwei, und der vordere wäre eine Wirkung ([[LET-05]]). Zwei Ausdrücke neben einer Definition sind dagegen zwei, und der vordere, `(f 1)`, ist ein `Int` vor dem letzten Ausdruck, also ein Fehler ([[LET-12]]):

```fuga finding=E-TYP-08@2
(defop f [(x Int)] -> Int x)
(f 1)
(f 2)
```

Steht auf oberster Ebene kein Ausdruck, hat `main` keinen und ist leer ([[TICK-04]]).

## Modell

```python
DEFINITIONS = ('module', 'use', 'defop', 'defrecord', 'defenum', 'definterface', 'instance', 'defisland',   # kern 1.1
               'derive', 'defnative')                                                                        # IFACE-07, NATIVE-23


def is_definition(tree, trees, brought=()):
    """Is this a definition of the program? A defop named derive hides that word (LET-11), also one among the names that
    use brought (chapter 70)."""
    head = tree.items[0].text if is_call(tree) else None
    return head in DEFINITIONS and not (head == 'derive' and head in {d.items[1].text for d in definitions(trees, 'defop')} | {*brought})


def expressions(trees):
    """The forms on the top level that form the island main: all but the definitions and the declarations (TICK-05)."""
    return [tree for tree in trees if not is_definition(tree, trees) and not is_declaration(tree)]
```
