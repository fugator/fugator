---
type: rule
id: STEP-52
title: "Zwei laufende Schritte beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-52 Zwei laufende Schritte beim Swap

> Stehen die Partner zweier laufender Schritte in der neuen Fassung nicht in zwei Teilen eines `together`, ist die Stelle ein Verlust.

## Modell

```python
def stands_together(running, side):
    """Can a sequence stand in all these steps of B at once: do any two of them lie in two parts of a together?"""
    return all(shared(q, r) in togethers(side) for q in running for r in running if q < r)


def shared(q, r):
    """The place of the innermost form around both."""
    return next(q[:i] for i in range(len(q), -1, -1) if q[:i] == r[:i])
```
