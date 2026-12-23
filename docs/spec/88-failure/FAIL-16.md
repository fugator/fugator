---
type: rule
id: FAIL-16
title: "Der Typ von `raise`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-16 Der Typ von `raise`

> `(raise e)` hat den Typ, den seine Stelle erwartet; legt nichts ihn fest, ist es `E-TYP-01`.

## Modell

```python
def raised_beside(t):
    """Beside a number, + and the like take a number or a vector of such numbers; of a raise there, where nothing else fixes
    its type, they expect the number."""
    for args, out in t.facts.notes.get('waits', []):
        known = [a for a in args if numeric(seen(a, t))]
        for a in args:
            if known and any(resolved(a) is resolved(r) for r in t.facts.notes.get('raised', [])) and plain(resolved(a)):
                unify(known[0], a, t.trail)
                waiting(t)


NUMBERS.append(raised_beside)
```
