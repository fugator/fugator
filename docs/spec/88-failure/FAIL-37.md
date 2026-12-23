---
type: rule
id: FAIL-37
title: "Hinweis: Hier kann etwas scheitern, und dann bleibt etwas stehen"
status: decided
diagnostic: W-HINWEIS-30
decisions:
  - "[[ADR-0125]]"
---
# FAIL-37 Hinweis: Hier kann etwas scheitern, und dann bleibt etwas stehen

> Kann an einer Stelle etwas scheitern, ein Aufruf (S2a) oder die Verknüpfung zweier Raster, deren Größe erst zur Laufzeit feststeht, und bliebe dann eine Zelle, eine Wirkung, ein Ausgang oder ein Port ohne Wert, gibt `check` dort einen Hinweis und nennt, was ohne Wert bliebe.

## Modell

```python
@rule('FAIL-37')
def fails_unseen(facts):
    places = [(call, what, False) for call, what in failing(facts).values()]
    places += [(n, f'{n.items[0].text} über zwei Raster, deren Größen der Text nicht zeigt', True) for n in loose_sizes(facts)]
    for node, what, outward in places:
        kept = kept_after(node.path, facts, outward=outward)
        if kept:
            yield Finding('W-HINWEIS-30', node.line, f'hier kann etwas scheitern ({what}); dann bleibt ohne neuen Wert: {", ".join(dict.fromkeys(k.name for k in kept))}')
```
