---
type: rule
id: FILE-06
title: "Ein Bild, das noch nicht entpackt ist"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-06 Ein Bild, das noch nicht entpackt ist

> Ist das Bild zur Zeit `t` noch nicht entpackt, gilt das zuletzt gezeigte dieses Films.

Satz N6 zu F1, Karte 1 ([[ADR-0133]]). Das Programm kann an jede Stelle springen, der Rechner nicht. In einem Film, der für das Netz gepackt ist (H.264), dauert ein Sprung je nach Datei; so lange steht das vorige Bild. `on_the_wall` bekommt je Tick das Bild, das gilt, und je Bild die Zahl der Ticks, die der Host zum Entpacken braucht. Hier springt `t` in Tick 1 von 3 s auf 1 s, und das braucht drei Ticks:

```pycon
>>> on_the_wall([75, 25, 25, 26, 26, 27], {25: 3, 26: 1})
[75, 75, 75, 75, 26, 27]
>>> on_the_wall([25, 25, 26], {25: 1})
[None, 25, 26]
```

Vor dem ersten Bild, das der Host je entpackt hat, gilt [[FILE-24]]. Welches Bild wegen dieser Regel stand, ist ein Eingang des Ticks ([[MEDIA-05]]). Wie lange ein Sprung dauert, sagt das Handbuch des Hosts.

## Modell

```python
def on_the_wall(wanted, takes):
    """What stands in each tick: the picture that is to stand, or, while the host has not unpacked it, the last one shown.
    takes: how many ticks the host needs for a picture from the first tick that asks for it; none where it is not named."""
    shown_, out = None, []
    for k, frame in enumerate(wanted):
        if k >= wanted.index(frame) + takes.get(frame, 0):
            shown_ = frame
        out.append(shown_)
    return out
```
