---
type: rule
id: DEVICE-03
title: "Zwei Einträge auf einer Adresse"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-03 Zwei Einträge auf einer Adresse

> Nennen zwei Einträge eines Geräts dieselbe Adresse, nehmen beide jede ihrer Nachrichten.

Satz N3 zu F1 ([[ADR-0124]]). So liest man einen Regler zugleich als Wert und als Events:

```pycon
>>> pult, = read('(OscIn p :port 8000 :out [(hell Float :init 0.0) (bewegt (Events Float) :at "/hell")])')
>>> delivered([pult], '/hell', [0.5])
[('hell', 0.5), ('bewegt', 0.5)]
```

## Modell

```python
def delivered(trees, address, args):
    """What the first OscIn among these trees delivers for one message: (output, value) for each entry that takes it."""
    tree, found = next(t for t in trees if t.items[0].text == 'OscIn'), defined(trees)
    out = [(e.name.text, taken(e, found, address, args)) for e in own_entries(tree)]
    return [(name, value) for name, value in out if value is not None]
```
