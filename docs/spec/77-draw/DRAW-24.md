---
type: rule
id: DRAW-24
title: "Ein neues Ziel ist leer"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-24 Ein neues Ziel ist leer

> Ein neues Ziel ist leer: jede Zahl 0, jedes `Bool` false, jede `Color` (0, 0, 0, 0), jedes Enum sein erster Fall.

Satz N17a, aus N10 von [[ADR-0092]] ([[ADR-0094]], P7). Ein Mesh ohne Dreieck zeichnet nichts, und das Ziel bleibt leer:

```pycon
>>> picture('(draw (mesh (list Vec2)) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))', 2, 1, None)
'2x1[(0.0 0.0 0.0 0.0);(0.0 0.0 0.0 0.0)]'
```

Ein Record aus Rastern ([[DRAW-38]]) mit einem Feld aus `Float`, einem aus `Bool` und einem aus einem Enum: `Bool` und Enum nehmen nur den mittleren Probepunkt ([[DRAW-44]]); in den Texeln, deren Mitte das Dreieck nicht deckt, bleiben sie false und `(Leer)`. Das `Float` ist der Mittelwert der 16 Probepunkte, von denen die ungedeckten 0.0 bleiben: 0.375, wo das Dreieck 6 deckt, 0.0 unten rechts.

```pycon
>>> picture('''(defenum Art (Leer) (Voll))
... (defrecord Probe (hell Float) (da Bool) (art Art))
... (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace
...   :fragment (fn [f i] (Probe :hell 1.0 :da true :art (Voll))))''', 2, 2)
'2x2[(Probe :hell 1.0 :da true :art (Voll));(Probe :hell 0.375 :da false :art (Leer))|(Probe :hell 0.375 :da false :art (Leer));(Probe :hell 0.0 :da false :art (Leer))]'
```

## Modell

```python
def empty(kind):
    """The value of an empty texel of a field of this kind; the kind of an enum is ('enum', its first case)."""
    if isinstance(kind, tuple):
        return Case(kind[1], ())
    return {'Float': 0.0, 'Int': 0, 'Bool': False, 'Color': Color((0.0, 0.0, 0.0, 0.0)),
            'Vec2': Vector((0.0, 0.0)), 'Vec3': Vector((0.0, 0.0, 0.0)), 'IVec2': Vector((0, 0)), 'IVec3': Vector((0, 0, 0))}[kind]
```
