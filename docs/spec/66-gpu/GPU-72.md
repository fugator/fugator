---
type: rule
id: GPU-72
title: "Ein defop, dessen Ergebnis auf der GPU liegt"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
---
# GPU-72 Ein `defop`, dessen Ergebnis auf der GPU liegt

> Gibt der Körper eines `defop`, der nicht geliftet wird, auf oberster Ebene einen `(GpuValue T)`, wo sein Ergebnis `T` heißt, ist der Aufruf `E-TYP-09`, und die Meldung nennt den Weg.

TODO

## Modell

```python
def defop_of_result(node, facts):
    """The defop whose result this expression is, the last of its body, or None."""
    return next((defop for defop, b in facts.notes.get('defops', []) if defop.items[-1].path == node.path), None)


def calls_on_top(defop, facts):
    """The places on the top level where the defop is called, not lifted, or named as a value."""
    places = [use.path for use, callee in operator_names(facts) if callee is defop]
    calls = [node_at(facts, place[:-1] if place[-1] == 0 else place) for place in places]
    return [call for call in calls if not lifts(call, facts) and on_top(call, facts)]
```
