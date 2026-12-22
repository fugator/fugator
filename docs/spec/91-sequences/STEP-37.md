---
type: rule
id: STEP-37
title: "Ein eigener Kontext"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-37 Ein eigener Kontext

> Jede Handlung, jeder Warteschritt, jeder Schritt, der dauert, und alles, was der Ablauf an einem `let`, `if`, `when`, `match` oder `repeat` rechnet, ist für `(entered?)` ein eigener Kontext; er tritt ein, so oft der Ablauf dort ankommt.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2). Karte 6 setzt es voraus: Ein Schritt hat einen Anfang, und `(entered?)` fragt danach ([[ENTER-01]], [[ENTER-02]]).

```fuga clean value=1,2,2,1,2,2
(sequence (repeat (stay (if (entered?) 1 2) :for 0.05)))
```

An einer Handlung ist die Antwort immer ja, an der Bedingung eines `if` auch:

```fuga clean effects=1->p,-,1->p,-
(sequence (repeat (send (if (entered?) 1 2) -> p) (wait 0.0333)))
```

```fuga clean value=1,1,1
(sequence (repeat (if (entered?) (stay 1 :for 0.0) (stay 2 :for 0.0))))
```

Ein Operator, der `(entered?)` liest, fragt nach dem Schritt, in dem sein Aufruf steht ([[DEFOP-17]]):

```fuga clean value=true,false,true,false
(defop frisch [] -> Bool (entered?))
(sequence (repeat (stay (frisch) :for 0.0333)))
```

## Modell

```python
def context_of_step(node, run):
    """What the sequence comes to is a context of its own for (entered?)."""
    run.fresh[(node.path, ENTRY)] = True


BRANCHES.append(lambda node, k, facts: k > 0 and noted(node, 'sequences', facts))
BEGINS_ANEW.append(lambda node, facts: noted(node, 'sequences', facts) or any(
    node is n and what not in ('waits', 'lasts', None) for s, steps in sequences(facts) for what, n in steps))    # STEP-18
```
