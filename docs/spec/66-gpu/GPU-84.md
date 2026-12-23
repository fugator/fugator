---
type: rule
id: GPU-84
title: "Ein Raster und ein Pool auf der GPU aus etwas anderem"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
implementation: "`only_texels` und `texels_written` hier, `raster_made` in [[67-rasters]] und `fixed_size` in [[54-types]]; der Prüfer der Typen gibt den Befund."
---
# GPU-84 Ein Raster und ein Pool auf der GPU aus etwas anderem

> Ein Raster und ein Pool auf der GPU aus etwas anderem als Texel-Typen sind `E-TYP-09`, wo keine andere Regel dort einen Code nennt.

Satz N12 zu den Punkten W1 und P4 ([[ADR-0111]], ohne Karte); welche Typen Texel-Typen sind, sagt [[RASTER-90]]. Wo ein Typ dasteht, steht der Fehler an ihm, auch wenn nichts den Operator ruft:

```fuga finding=E-TYP-09@1
(defop f [(b (Texture String))] -> Int 1)
1
```

```fuga finding=E-TYP-09@1
(defrecord Bild (r (Volume (List Int))))
1
```

Sonst steht er am `generate`, am `fill` oder am `pool`:

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (Some 1.0)))
```

```fuga finding=E-TYP-09@1 size=2x1
(fill (rel 1.0) "a")
```

```fuga finding=E-TYP-09@1
(count (pool Id :capacity 4))
```

```fuga finding=E-TYP-09@2
(defrecord Reihe (werte (List Int)))
(count (pool Reihe :capacity 4))
```

```fuga finding=E-TYP-09@2
(defenum Marke (Mit Id) (Ohne))
(count (pool Marke :capacity 4))
```

Ein Record zählt mit allen seinen Feldern:

```fuga finding=E-TYP-09@2 size=2x1
(defrecord Marke (wann Duration))
(generate (rel 1.0) (fn [p] (Marke :wann (seconds 1.0))))
```

Nennt schon eine andere Regel dort den Fehler, bleibt es bei ihrem Code: `E-GPU-04` für einen String oder eine Liste im GPU-Körper ([[GPU-41]], [[GPU-29]]) und `E-GPU-08` für ein Feld `Id` im Element eines Pools auf der GPU ([[GPU-33]]):

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] "a"))
```

```fuga finding=E-GPU-08@2
(defrecord Teilchen (id Id) (x Float))
(count (pool Teilchen :capacity 4))
```

Aus Texel-Typen geht beides:

```fuga clean value=gpu[0]
(defrecord Teilchen (pos Vec2) (alter Float))
(count (pool Teilchen :capacity 8))
```

## Modell

```python
def only_texels(typ, node, t):
    """What stands as the texels of a raster at this node is a texel type. Where the delegate of a generate gives a String or
    a list, GPU-29 and GPU-41 name the code."""
    whole = seen(typ, t)
    part = no_texel_at(whole, node, t)
    if part is None or node.items[0].text == 'generate' and whole.name in ('String', 'List'):
        return
    t.unfit(whole, 'E-TYP-09', node.line, f'ein Texel hat einen Texel-Typ, nicht {show_type(part)}')


def texels_written(typ, node, t):
    """(Texture T), (Volume T) and (GpuValue T) as they are written; what the program defines is known only later."""
    if shape(typ) and not is_variable(typ.args[0]):
        t.at_end.append(lambda: only_texels(typ.args[0], node, t))


WRITTEN.append(texels_written)
```
