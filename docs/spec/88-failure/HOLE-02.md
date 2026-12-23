---
type: rule
id: HOLE-02
title: "`check` führt, was unfertig ist"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# HOLE-02 `check` führt, was unfertig ist

> `check` führt jedes Loch als unfertig, mit seiner Zeile und dem erwarteten Typ, und jeden Fall, der einem `match` oder einem `xfade` fehlt; das ist weder ein Fehler noch ein Hinweis.

## Modell

```python
def unfinished(trees):
    """(line, what) for each hole of the program, with the type its place expects, and for each match and xfade that lacks
    a case. The types are computed anew with a type nothing has fixed at each hole; for the checker a hole has any type
    (TYPE-06)."""
    facts = gather(trees)
    facts.notes['expected'] = {}
    typing(facts)
    out = []
    for node in {n.path: n for n in facts.notes.get('holes', [])}.values():
        at_head = node.path[:-1] in facts.notes['expected']
        typ = facts.notes['expected'].get(node.path[:-1] if at_head else node.path)
        shown = 'ein beliebiger Typ' if typ is None or isinstance(resolved(typ), Var) else show_type(typ)
        out.append((node.line, f'_ am Kopf eines Aufrufs, für den Aufruf erwartet: {shown}' if at_head else f'_, erwartet: {shown}'))
    return out + [(node.line, f'einem {text_of(node.items[0])} fehlt {", ".join(cases)}') for node, cases in facts.notes.get('missing-cases', {}).values()]
```
