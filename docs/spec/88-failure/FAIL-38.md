---
type: rule
id: FAIL-38
title: "Hinweis: Hier gibt es nichts zu fangen"
status: decided
diagnostic: W-HINWEIS-31
decisions:
  - "[[ADR-0125]]"
---
# FAIL-38 Hinweis: Hier gibt es nichts zu fangen

> Steht in einem `try` oder `catch` nichts, was scheitern kann, kein Loch, keine Rekursion, keine Größe, die erst zur Laufzeit feststeht, und kein Name, dessen Wert fehlen kann, gibt `check` einen Hinweis.

## Modell

```python
def tries(facts):
    """(the try as it was written, its catch, is it one with :hold) for each try the reader wrote out (FAIL-22, FAIL-23)."""
    for m in facts.notes.get('matches', []):
        if text_of(m.items[2].items[1]).endswith(CAUGHT):
            b = let_binding(m.path, facts)
            held = b is not None and b.name.endswith(CAUGHT)
            yield tree_at(facts, b.place) if held else m, m.items[1], held


def may_lack(e, facts):
    """Is there something in this expression, or behind a name in it, whose value can lack?"""
    lacking = [n.path for n in facts.notes.get('forms', []) if n.items[0].text == 'raise' or n.items[0].text.endswith('!')
               or any(text_of(a) == ':blend' and not is_keyword(b) for a, b in zip(n.items, n.items[1:]))]               # DRAW-96
    lacking += [n.path for n in facts.notes.get('holes', []) + loose_sizes(facts)] + [*facts.notes.get('missing-cases', {}), *facts.notes.get('apart', {})]
    leads = [(u, form.path) for u in facts.uses for form in led_to(u, facts)]
    parts = [e.path]
    for p in parts:                                       # it grows
        here = lambda q: lies_in(q, p) and (p == e.path or not caught(q, p, facts))
        if any(map(here, lacking)) or any(here(u.path) and lies_in(u.path, form) for u, form in leads):
            return True
        for u in facts.uses:
            if here(u.path) and u.binding is not None and not u.in_prev:
                forms = [form for v, form in leads if v is u]
                if bound_by_let(u.binding, facts):
                    forms = [u.binding.place + (1, 2 * u.binding.index + 1)]
                elif not forms and any(u is c for c in facts.notes.get('called', [])) and u.binding.index is not None:
                    return True                           # what a parameter calls, only its call says
                parts += [f for f in forms if f not in parts]
    return False


@rule('FAIL-38')
def nothing_to_catch(facts):
    by_try = {c.path for t, c, held in tries(facts)}
    for c in facts.notes.get('catches', []):
        if not may_lack(c.items[1], facts):
            yield Finding('W-HINWEIS-31', c.line, f'in diesem {"try" if c.path in by_try else "catch"} kann nichts scheitern')
```
