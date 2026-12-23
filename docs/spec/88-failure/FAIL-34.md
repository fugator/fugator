---
type: rule
id: FAIL-34
title: "Was scheitern kann"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-34 Was scheitern kann

> Ein Aufruf kann scheitern, wenn sein Operator ein `!` der Bibliothek oder `raise` ist, wenn im Körper seines `defop` ein Ausdruck steht, der scheitern kann, oder wenn eine Funktion, die er bekommt, es kann. Was in `catch` steht oder zwischen `try` und seinem `:else` oder `:hold`, zählt dabei nicht.

## Modell

```python
def can_fail(facts):
    """(line, text) for each defop whose call can fail, and why."""
    found = failing(facts)
    for defop, b in facts.notes.get('defops', []):
        why = next((what for q, (n, what) in sorted(found.items(), key=lambda e: e[0]) if lies_in(q, defop.path) and not caught(q, defop.path, facts)), None)
        if why is not None:
            yield defop.line, f'{b.name}: {why}'
```
