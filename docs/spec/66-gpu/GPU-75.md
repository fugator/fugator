---
type: rule
id: GPU-75
title: "Ein Raster und ein Pool auf der GPU aus etwas anderem"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
---
# GPU-75 Ein Raster und ein Pool auf der GPU aus etwas anderem

> Ein Raster und ein Pool auf der GPU aus etwas anderem als Texel-Typen sind `E-TYP-09`, wo keine andere Regel dort einen Code nennt.

Satz N12 zu den Punkten W1 und P4 ([[ADR-0111]], ohne Karte); welche Typen Texel-Typen sind, sagt [[RASTER-78]]. Wo ein Typ dasteht, steht der Fehler an ihm, auch wenn nichts den Operator ruft:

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

Auch der Typ, den ein Lauf bekommt, muss passen:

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
def texel_variables(typ, sig):
    """The type variables that stand behind Texture, Volume or GpuValue in this type of a signature."""
    typ = resolved(typ)
    behind = variables_in(typ.args[0], sig) if shape(typ) else set()
    return behind.union(*(texel_variables(part, sig) for part in typ.args))


def texel_variables_of(sig):
    return set().union(*(texel_variables(typ, sig) for typ in [*sig.positional, *(typ for typ, value in sig.named.values()), sig.result]))


def only_texels(typ, node, t):
    """What stands as the texels of a raster at this node is a texel type, or a type variable the signature of its defop puts
    behind Texture, Volume or GpuValue (RASTER-88). Where the delegate of a generate makes its value there, or gives a
    String or a list, GPU-29, GPU-41 and GPU-74 name the code (RASTER-82)."""
    whole = seen(typ, t)
    part = no_texel(whole, t)
    if part is None or node.items[0].text == 'generate' and whole.name in ('String', 'List'):
        return
    if any(lies_in(node.path, place) and part.name in texel_variables_of(sig) for place, sig in t.signatures.items()):
        return
    t.report('E-TYP-09', node.line, f'ein Texel hat einen Texel-Typ, nicht {show_type(part)}')


def texels_written(typ, node, t):
    """(Texture T), (Volume T) and (GpuValue T) as they are written; what the program defines is known only later."""
    if shape(typ) and not is_variable(typ.args[0]):
        t.at_end.append(lambda: only_texels(typ.args[0], node, t))


WRITTEN.append(texels_written)
```
