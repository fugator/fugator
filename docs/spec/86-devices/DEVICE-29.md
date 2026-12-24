---
type: rule
id: DEVICE-29
title: "Wie eine Taste heißt"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-29 Wie eine Taste heißt

> `pressed` eines `Keyboard` nennt eine Taste mit dem Namen, den der Standard des W3C ihr gibt (`KeyboardEvent.key`), und `text` liefert, was getippt ist.

Satz N29 zu P5 ([[ADR-0124]]). Umschalt und a zusammen: `pressed` liefert `"Shift"` und `"A"`, `text` nur `"A"`. Ein Anschlag nennt die Stelle der Taste, ihren Namen und was getippt ist:

```pycon
>>> keys_delivered([('down', 'ShiftLeft', 'Shift', ''), ('down', 'KeyA', 'A', 'A')])
[('pressed', 'Shift'), ('held', ('Shift',)), ('pressed', 'A'), ('held', ('Shift', 'A')), ('text', 'A')]
```

## Modell

```python
def keys_delivered(strokes):
    """What a Keyboard delivers for what the system reports: ('down', place, name, text) and ('up', place), the place
    telling two keys apart."""
    held, out = {}, []
    for what, place, *more in strokes:
        if what == 'down':
            if place not in held:                         # a key that is held presses once (DEVICE-31)
                held[place] = more[0]
                out += [('pressed', more[0]), ('held', tuple(held.values()))]
            if more[1]:
                out.append(('text', more[1]))
        elif place in held:
            out += [('released', held.pop(place)), ('held', tuple(held.values()))]    # by the name it was pressed with (DEVICE-30)
    return out
```
