---
type: rule
id: FAIL-39
title: "Hinweis: Ein Ersatz in einer Zelle einer exakten Island"
status: decided
diagnostic: W-HINWEIS-32
decisions:
  - "[[ADR-0125]]"
---
# FAIL-39 Hinweis: Ein Ersatz in einer Zelle einer exakten Island

> Geht der Ersatz eines `try` in einer Island mit `:exact` in eine Zelle, gibt `check` einen Hinweis.

## Modell

```python
@rule('FAIL-39')
def made_up_in_a_cell(facts):
    heads = [island_head(n) for n in facts.notes.get('islands', [])]
    places = belonging([e.path for head in heads if head is not None and is_exact(head) for e in head.body], facts)
    for node, c, held in tries(facts):
        cells = [k.name for k in kept_after(node.path, facts, False, outward=True, into=True) if k.kind == 'cell']
        if cells and any(lies_in(node.path, p) for p in places):
            yield Finding('W-HINWEIS-32', node.line, f'der Ersatz dieses try geht in einer exakten Island in {", ".join(dict.fromkeys(cells))}')
```
