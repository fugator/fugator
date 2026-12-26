---
type: rule
id: TRACK-12
title: "Ein Sensor, der senkrecht nach unten schaut"
status: proposed
decisions:
  - "[[ADR-0178]]"
---
# TRACK-12 Ein Sensor, der senkrecht nach unten schaut

> Schaut der Sensor eines `Tracker` weniger als 10 Grad neben der Senkrechten nach unten, zeigt z in einem `Body` waagrecht dorthin, wohin der obere Rand seines Bilds zeigt, und x nach rechts, wie es jemand sieht, der z entgegenschaut.

Satz N1 ([[ADR-0178]]), die Antwort auf [[NR-239]]. Hängt der Sensor an der Decke und schaut auf den Boden, gilt für x und z dieser Satz statt [[TRACK-03]]. y zeigt auch hier nach oben; der Boden liegt also bei minus der Höhe, in der er hängt. Ein Knie steht im Bild auf der Seite des oberen Rands und rechts der Mitte, 2 m unter ihm:

```pycon
>>> str(in_the_room((500, -1000, 2000), up=(0, 0, -1)))
'(-0.5 -2.0 1.0)'
```

Es ist dasselbe wie bei einem Sensor an der Wand, den man immer weiter nach unten kippt: Was vor ihm lag, liegt am oberen Rand seines Bilds. Beim Aufhängen zählt darum, wie herum er hängt.

Ganz senkrecht hängt nie einer. Kippt er etwas zur Seite, hier um 8,8 Grad, bleibt die Richtung von z; der Punkt in der Mitte seines Bilds, 4,25 m weit weg, liegt dann seitlich von ihm. Bei 10,4 Grad gilt wieder „waagrecht vom Sensor weg“, und der Punkt in der Mitte liegt vor ihm:

```pycon
>>> str(in_the_room((0, 0, 4250), up=(13 / 85, 0, -84 / 85)))
'(-0.6499999761581421 -4.199999809265137 0.0)'
>>> str(in_the_room((0, 0, 3050), up=(11 / 61, 0, -60 / 61)))
'(0.0 -3.0 0.550000011920929)'
```

Ohne die 10 Grad drehte schon das Rauschen seiner Neigungsmessung den ganzen Raum. Ist er zum oberen Rand seines Bilds hin gekippt, sagen beide Sätze dasselbe, und an der Grenze springt nichts:

```pycon
>>> str(in_the_room((0, 0, 4250), up=(0, -13 / 85, -84 / 85))), str(in_the_room((0, 0, 3050), up=(0, -11 / 61, -60 / 61)))
('(0.0 -4.199999809265137 0.6499999761581421)', '(0.0 -3.0 0.550000011920929)')
```

Kippt er weiter als 10 Grad zu einer anderen Seite, liegt vorn für ihn dort. So nah an der Grenze hängt man ihn darum nur zum oberen Rand hin gekippt.

## Modell

```python
def ahead_of(up):
    """Where z points, on the axes of the sensor and one long: where it looks (TRACK-03), and where it looks almost straight
    down or up, the upper or the lower edge of its picture (TRACK-12, TRACK-13)."""
    steep = math.hypot(up[0], up[1]) < math.sin(math.radians(10))
    axis = 1 if steep else 2
    level = [(i == axis) - up[axis] * u for i, u in enumerate(up)]      # what of this axis is level
    size = math.hypot(*level)
    return [part / (math.copysign(size, up[2]) if steep else size) for part in level]
```
