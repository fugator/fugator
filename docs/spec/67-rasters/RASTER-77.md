---
type: rule
id: RASTER-77
title: "In welcher Größe prev nach einer neuen Bezugsgröße liest"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# RASTER-77 In welcher Größe `prev` nach einer neuen Bezugsgröße liest

> Dann liest `prev` in diesem Tick jedes Raster der Zelle in der Größe, die es im Startwert in diesem Tick hätte.

Satz S29 aus F11 ([[ADR-0104]], ohne Karte; beantwortet [[NR-84]]); „dann“ ist, wenn sich die Bezugsgröße der Island ändert ([[RASTER-76]]). Wie umgerechnet wird, sagt [[RASTER-58]], mit `:resize` [[RASTER-71]] und [[RASTER-72]]. Im Korpus der Fall von [[RASTER-60]]: `(prev s (generate (rel 1.0) (fn [p] p.uv.x)))`, und der Ausgang wächst von 2 × 1 auf 4 × 1. Die Zelle hält `2x1[0.25;0.75]`, der Startwert hätte in diesem Tick 4 × 1:

```pycon
>>> start = Raster((4, 1), (0.125, 0.375, 0.625, 0.875))
>>> print(held_anew(Raster((2, 1), (0.25, 0.75)), start))
4x1[0.25;0.375;0.625;0.75]
```

Hat das Raster im Startwert eine Größe, die nicht an der Bezugsgröße hängt, wie `(vox 96 96 96)` in `17-rauch` oder `(pixels 640 360)`, bleibt es, wie es ist; ebenso ein Wert, der kein Raster ist. Bei einem Record gilt der Satz für jedes Raster darin ([[RASTER-08]]):

```pycon
>>> print(held_anew(Raster((2, 1), (0.25, 0.75)), Raster((2, 1), (0.0, 0.0))))
2x1[0.25;0.75]
>>> print(held_anew(0.5, 0.0))
0.5
>>> held = Record('Feld', (('a', Raster((2, 1), (0.25, 0.75))), ('b', Raster((1, 1), (2,)))))
>>> print(held_anew(held, Record('Feld', (('a', Raster((4, 1), (0.0, 0.0, 0.0, 0.0))), ('b', Raster((1, 1), (0,)))))))
(Feld :a 4x1[0.25;0.375;0.625;0.75] :b 1x1[2])
```

Ein Lauf des Modells hat eine Bezugsgröße ([[RASTER-15]]); darum zeigt nur die Funktion, was der Satz rechnet.

## Modell

```python
def held_anew(held, start, resize=None):
    """What prev reads from a cell in the tick in which the reference size of its island changed: each raster at the size
    it has in the start value of this tick, converted as RASTER-58 says or as :resize names it (RASTER-71, RASTER-72);
    with :reset the whole start value once any of them changed."""
    if isinstance(held, Raster) and isinstance(start, Raster) and held.size != start.size:
        return start if resize == ':reset' else resized_nearest(held, start.size) if resize == ':nearest' else GUARD['resized'](held, start.size)
    if not (hasattr(held, 'fields') and type(held) is type(start)):
        return held
    fields = tuple((name, held_anew(v, s, resize)) for (name, v), (_, s) in zip(held.fields, start.fields))
    return start if resize == ':reset' and fields != held.fields else replace(held, fields=fields)
```
