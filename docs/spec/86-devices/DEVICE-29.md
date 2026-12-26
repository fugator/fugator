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
    telling two keys apart, ('before', place, name) for a key that was down when the window came to the front or the
    Keyboard began (PLUG-13), and ('away',) when another window comes to the front (PLUG-12)."""
    held, before, out = {}, {}, []
    for what, *more in strokes:
        if what == 'before':
            before[more[0]] = more[1]
        elif what == 'down' and more[0] not in before:
            place, name, text = more
            if place not in held:                         # a key that is held presses once (DEVICE-31)
                held[place] = name
                out += [('pressed', name), ('held', tuple(held.values()))]
            if typed(text, [*held.values(), *before.values()]):
                out.append(('text', text))
        elif what != 'down':
            before = {place: name for place, name in before.items() if what == 'up' and place != more[0]}
            for place in [*held] if what == 'away' else more:
                if place in held:
                    out += [('released', held.pop(place)), ('held', tuple(held.values()))]    # by the name it was pressed with (DEVICE-30)
    return out
```
