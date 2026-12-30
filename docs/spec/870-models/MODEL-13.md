---
type: rule
id: MODEL-13
title: "Die Folge der Gelenke"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-13 Die Folge der Gelenke

> `joints` hat ein Gelenk je Knoten der Szene, die die Datei als Vorgabe nennt, sonst ihrer ersten, und ohne Szene keines, erst einen Knoten und dann seine Unterknoten, in der Folge der Datei.

Satz N13 ([[ADR-0200]]). So steht ein Gelenk immer hinter dem, an dem es hängt, und ein einziges `fold` rechnet alle Lagen ([[MODEL-36]]). An der Figur hängen Arm und Bein, am Arm die Hand:

```pycon
>>> figur = Knot('figur', (Knot('arm', (Knot('hand'),)), Knot('bein')))
>>> [name for name, parent in joints_of([figur])]
['figur', 'arm', 'hand', 'bein']
>>> [name for name, parent in joints_of([Knot('links', (Knot('a'),)), Knot('rechts')])], joints_of([])
(['links', 'a', 'rechts'], [])
```

Von mehreren Szenen zählt eine, und eine Datei darf auch ohne sein:

```pycon
>>> scene_read(['probe', 'show'], 1), scene_read(['probe', 'show'], None), scene_read([], None)
('show', 'probe', None)
```

## Modell

```python
@dataclass(frozen=True)
class Knot:
    """A node of a model file, as far as the model knows it: its name, what hangs below it and the parts that stand at it."""
    name: str = ''
    below: tuple = ()
    parts: tuple = ()


def joints_of(knots, parent=-1, before=0):
    """(name, parent) for each joint of a scene with these nodes at its top; before: how many joints come before them."""
    out = []
    for knot in knots:
        place = before + len(out)
        out += [(knot.name, parent), *joints_of(knot.below, place, place + 1)]
    return out


def scene_read(scenes, named):
    """The scene of a file that counts; named: the place of the one it names, or None."""
    return scenes[named or 0] if scenes else None
```
