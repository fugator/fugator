---
type: rule
id: TRACK-03
title: "Vom Sensor aus, in Metern"
status: decided
decisions:
  - "[[ADR-0169]]"
---
# TRACK-03 Vom Sensor aus, in Metern

> Die Lagen in einem `Body` zählen in Metern vom Sensor aus: x nach rechts, wie es jemand sieht, der zum Sensor schaut, y senkrecht nach oben und z waagrecht vom Sensor weg.

Satz N3 zu F1 und P1 ([[ADR-0169]]). Es sind die Richtungen der Welt, die die Kamera zeigt ([[CAM-08]]): Steht der Sensor an der Wand, ist die rechte Hand auch im Bild rechts, wie im Spiegel. Eine Azure Kinect zählt Millimeter, x aus ihrer eigenen Sicht nach rechts, y nach unten und z nach vorn. Eine Hand links von ihr und über ihr:

```pycon
>>> str(in_the_room((-500, -750, 1500)))
'(0.5 0.75 1.5)'
```

Hängt sie schräg, rechnet der Host die Neigung heraus; wo oben ist, misst sie selbst. Hier ist sie so nach unten gekippt, dass ihr Blick auf 2 m um 1,5 m fällt, und ein Kopf ist genau in der Mitte ihres Bilds, 2,5 m weit weg:

```pycon
>>> str(in_the_room((0, 0, 2500), up=(0, -0.8, -0.6)))
'(0.0 -1.5 2.0)'
```

Auch wenn sie auf der Seite liegt, ist y oben:

```pycon
>>> str(in_the_room((750, -500, 1500), up=(1, 0, 0)))
'(0.5 0.75 1.5)'
```

Und wenn sie nach unten und zur Seite zugleich gekippt ist:

```pycon
>>> str(in_the_room((500, -1500, 750), up=(0.48, -0.64, -0.6)))
'(0.5 0.75 1.5)'
```

Bei einem Sensor, der seine Neigung nicht misst, nimmt der Host an, dass er gerade steht. Was gilt, wenn einer senkrecht nach unten oder oben schaut, ist offen ([[NR-239]]).

## Modell

```python
def in_the_room(place, up=(0, -1, 0)):
    """The place of a joint as a Body has it, from what the sensor measures: millimetres along its own axes, x to its
    right, y down, z ahead. up is the direction it measures as up, one long, on the same axes."""
    def along(axis):
        return sum(a * b for a, b in zip(place, axis))
    level = math.hypot(up[0], up[1])                                  # how much of its z axis is level
    if not level:
        open_question('NR-239', 'wohin x und z bei einem Sensor zeigen, der senkrecht schaut')
    ahead = tuple(((i == 2) - up[2] * u) / level for i, u in enumerate(up))
    right = (up[1] * ahead[2] - up[2] * ahead[1], up[2] * ahead[0] - up[0] * ahead[2], up[0] * ahead[1] - up[1] * ahead[0])
    return Vector(tuple(single(along(axis) / 1000) for axis in (right, up, ahead)))
```
