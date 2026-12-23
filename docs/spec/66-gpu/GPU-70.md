---
type: rule
id: GPU-70
title: "Ein Wert auf der GPU im GPU-Körper"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# GPU-70 Ein Wert auf der GPU im GPU-Körper

> In einem GPU-Körper sind `T` und `(GpuValue T)` derselbe Typ, auf oberster Ebene sind es zwei.

TODO

## Modell

```python
def two_types(t):
    """Where a (GpuValue T) met a T on the top level, that is a finding of the place (sides in 54-types)."""
    for node, text, code in t.sides:
        given = defop_of_result(node, t.facts)
        if given is not None:
            for call in calls_on_top(given, t.facts):
                t.report('E-TYP-09', call.line, f'{text}; auf oberster Ebene braucht es dort -> (GpuValue …), oder readback im Körper holt den Wert auf die CPU')
        elif on_top(node, t.facts):
            node, code = t.blamed(node, code) if code != 'E-TYP-10' else (node, code)
            t.report(code, node.line, f'{text}; ein Wert der GPU kommt nur über readback auf die CPU')


AT_LAST.append(two_types)
```
