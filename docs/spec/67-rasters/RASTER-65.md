---
type: rule
id: RASTER-65
title: "Eine feste Größe in zwei Dimensionen: pixels"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# RASTER-65 Eine feste Größe in zwei Dimensionen: `pixels`

> `(pixels x y)` ist die Größe einer Textur mit x Texeln in der Breite und y in der Höhe, aus zwei Zahlen vom Typ `Int`.

Satz S17 aus F7 ([[ADR-0104]], Karte 3, „A: (pixels 640 360)“; beantwortet [[NR-79]]). Eine eigene Form wie `vox` ([[RASTER-20]]); eine Liste bleibt eine Liste ([[COLL-05]]). Den Namen nimmt sie aus dem Korpus, wo `(pixels-of wand)` die Größe eines Ausgangs in Pixeln gibt:

```fuga clean value=640x360
(pixels 640 360)
```

```fuga clean value=2x1[1.0;1.0]
(generate (pixels 2 1) (fn [p] 1.0))
```

Ein Raster aus `pixels` braucht keine Bezugsgröße, und `size-of` gibt seine Größe:

```fuga clean value=2x1
(size-of (generate (pixels 2 1) (fn [p] 1.0)))
```

Die Seiten sind `Int`; eine `Float` nehmen die Typen nicht an, und eine Liste ist keine Größe. Die Typen der Raster kennt der Prüfer nicht, und das Modell hält an (Kasten `raster-signatures`):

```fuga clean open=raster-signatures
(pixels 2.0 1)
```

```pycon
>>> run_ticks(read('(pixels 2.0 1)'), 1)
Traceback (most recent call last):
    ...
NotModelled: raster-signatures: pixels in Zeile 1 mit 2.0, 1
```

```fuga clean open=raster-signatures
(generate [2 1] (fn [p] 1.0))
```

Eine Textur aus `pixels` hat zwei Dimensionen wie eine aus `(rel k)`; neben einem Volumen ist sie `E-GROESSE-01` ([[RASTER-22]]). Neben einer anderen Textur derselben Größe rechnet sie; ist die andere Größe verschieden, scheitert der Ausdruck im Lauf ([[RASTER-23]], [[RASTER-24]]). Zwei `pixels` mit verschiedenen Zahlen nennt [[RASTER-22]] nicht; dort hält das Modell an ([[NR-107]]):

```fuga finding=E-GROESSE-01@1
(+ (generate (pixels 2 1) (fn [p] 1.0)) (generate (vox 2 1 1) (fn [p] 1.0)))
```

```fuga clean value=2x1[3.0;3.0] size=2x1
(+ (generate (pixels 2 1) (fn [p] 1.0)) (generate (rel 1.0) (fn [p] 2.0)))
```

```fuga clean open=failure size=4x1
(+ (generate (pixels 2 1) (fn [p] 1.0)) (generate (rel 1.0) (fn [p] 2.0)))
```

```fuga clean open=NR-107
(+ (generate (pixels 2 1) (fn [p] 1.0)) (generate (pixels 4 1) (fn [p] 2.0)))
```

## Modell

`(pixels x y)` rechnet wie `(vox x y z)` ([[RASTER-20]]), mit zwei Seiten; seine Größe zeigt der Text wie die von `vox` (`size_source` in [[67-rasters]]).

```python
FORMS['pixels'] = eval_vox


def pixels_apart(facts):
    """Two (pixels …) with different numbers in the text meet; RASTER-22 does not name them (NR-107)."""
    for node in lifting_sites(facts):
        sources = [s for s in (size_source(a, facts) for a in node.items[1:] if shows_raster(a, facts))
                   if s is not None and s.items[0].text == 'pixels']
        if any(is_number(a) and is_number(b) and number_of(a) != number_of(b)
               for s in sources for t in sources for a, b in zip(s.items[1:], t.items[1:])):
            leave_open(facts, 'NR-107', f'zwei (pixels …) verschiedener Größe in Zeile {node.line}')


AFTER.append(pixels_apart)
```
