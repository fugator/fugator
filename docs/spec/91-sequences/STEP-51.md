---
type: rule
id: STEP-51
title: "Ein neuer Teil neben dem laufenden"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-51 Ein neuer Teil neben dem laufenden

> Kommt bei einem Swap in ein `together`, in dem der Ablauf steht, ein Teil neu hinzu, beginnt er im ersten Tick nach dem Swap.

## Modell

```python
def ended_part(part, running, side):
    """Is this step of B a part of a together in which the sequence stands, but not in this part? Only then does it matter that it has ended."""
    return part is not None and part[:-1] in togethers(side) and any(lies_in(r, part[:-1]) for r in running) and not any(lies_in(r, part) for r in running)


def togethers(side):
    return {node.path for node in side.facts.notes.get('together', [])}
```
