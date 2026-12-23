---
type: rule
id: FILE-83
title: "Höchstens eine Sekunde fehlt"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-83 Höchstens eine Sekunde fehlt

> Was gesendet ist, steht spätestens nach einer Sekunde in der Datei.

Satz N83 zu P16 ([[ADR-0133]]). Zu P16. Fällt um 18:00:05 der Strom aus, steht der Besucher von 18:00:03 in der Datei; was in der letzten Sekunde gesendet wurde, kann fehlen. Zeiten in Einheiten der Show:

```pycon
>>> sent = [(0 * SECOND, 'a'), (3 * SECOND, 'b'), (4 * SECOND, 'c'), (5 * SECOND - 1, 'd')]
>>> written_for_sure(sent, 5 * SECOND)
['a', 'b', 'c']
```

## Modell

```python
def written_for_sure(sent, now):
    """What stands in the file at this time, of lines sent at these times, whatever the host does: it may write sooner."""
    return [line for at, line in sent if now - at >= SECOND]
```
