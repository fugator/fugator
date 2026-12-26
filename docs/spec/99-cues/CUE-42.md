---
type: rule
id: CUE-42
title: "Die Leertaste"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-42 Die Leertaste

> `(key :space)` ist die Leertaste.

Satz N42 zu P8 ([[ADR-0170]]). Ihr Name im Standard ist ein Leerzeichen, und das kann man hinter `:` nicht schreiben:

```pycon
>>> desk_keys([('down', 'Space', ' ', ' '), ('up', 'Space'), ('down', 'Space', ' ', ' ')])
[('key', ':space'), ('key', ':space')]
```

## Modell

```python
KEY_WORDS = {' ': 'space'}     # a name of a key that no keyword can write -> how a Bind writes it
```
