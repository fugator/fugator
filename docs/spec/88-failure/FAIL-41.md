---
type: rule
id: FAIL-41
title: "Hinweis: Ein `raise` hält nichts an"
status: decided
diagnostic: W-HINWEIS-34
decisions:
  - "[[ADR-0125]]"
---
# FAIL-41 Hinweis: Ein `raise` hält nichts an

> Steht ein `raise` vor dem letzten Ausdruck eines Körpers, allein oder als Zweig eines `if` oder `when`, gibt `check` einen Hinweis: Es hält nichts an.

## Modell

```python
def before_the_last(path, facts):
    """Does this stand before the last expression of a body, alone or as a branch of an if or a when?"""
    if len(path) == 1:
        return path != expressions(facts.top)[-1].path
    up = around(path, facts)
    head, k = built_in(up, facts), next((k for k, e in enumerate(up.items) if e.path == path), 0)
    if head == 'if' and k > 1 or head == 'when' and k > 1 and path == up.items[-1].path:
        return before_the_last(up.path, facts)
    body = [e.path for e in island_head(up).body] if head == 'defisland' else [e.path for e in up.items[BODY_FROM.get(head, len(up.items)):]]
    return path in body[:-1]


@rule('FAIL-41')
def raise_before_the_last(facts):
    for n in forms_of(facts, 'raise'):
        if before_the_last(n.path, facts):
            yield Finding('W-HINWEIS-34', n.line, 'dieses raise hält nichts an: Was dahinter steht, läuft trotzdem')
```
