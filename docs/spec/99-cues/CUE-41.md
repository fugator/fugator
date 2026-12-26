---
type: rule
id: CUE-41
title: "Eine Taste am Pult"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-41 Eine Taste am Pult

> `(Bind (key :t) a)` löst die Aktion oder den Trigger `a` bei jedem Druck auf die Taste einmal aus, deren Name `KeyboardEvent.key` in Kleinbuchstaben `t` ist.

Satz N41 zu P8 ([[ADR-0170]]). Eine Aktion und ein Trigger, der auch sonst einer ist ([[SRC-19]]):

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.5|0.0],[0.5|1.0],[0.5|0.0]
(Trigger farben-neu)
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.5}))
(Bindings Desk (Bind (key :g) (Go M)) (Bind (key :f) farben-neu))
[(control w) (if (fired? farben-neu) 1.0 0.0)]
;; @ 2 Desk (key :g)
;; @ 4 Desk (key :f)
```

Der Name ist der, den auch `Keyboard` nennt ([[DEVICE-29]]), hier mit Umschalt, einer Pfeiltaste und einem A, das gehalten wird und darum nur einmal zählt ([[DEVICE-31]]):

```pycon
>>> desk_keys([('down', 'ShiftLeft', 'Shift', ''), ('down', 'KeyA', 'A', 'A'), ('down', 'KeyA', 'A', 'A'), ('down', 'ArrowRight', 'ArrowRight', '')])
[('key', ':shift'), ('key', ':a'), ('key', ':arrowright')]
```

## Modell

```python
def desk_keys(strokes):
    """The sources that go off for what a keyboard reports (keys_delivered in DEVICE-29)."""
    return [('key', ':' + KEY_WORDS.get(name, name.lower())) for what, name in keys_delivered(strokes) if what == 'pressed']
```
