---
type: rule
id: DEVICE-67
title: "Was ein Bild-Ausgang nimmt"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-TYP-09
implementation: "`for_a_picture` meldet `E-TYP-09` wie jeden Typfehler ([[TYPE-04]])"
---
# DEVICE-67 Was ein Bild-Ausgang nimmt

> Ein Bild-Ausgang nimmt ein Raster aus `Color` oder `Float` mit zwei Achsen; anderes ist `E-TYP-09`.

Satz N67 zu W7 ([[ADR-0124]]). Eine Zahl ist kein Bild; wer eine schreibt, hat meist vergessen, das Bild zu füllen.

```fuga clean value=() effects=2x1[1.0;1.0]->main size=2x1
(output main (generate (rel 1.0) (fn [p] 1.0)))
```

Eine Zahl, ein Text und eine Lampe voll Farbe:

```fuga finding=E-TYP-09@1 size=2x1
(output main 1.0)
```
```fuga finding=E-TYP-09@1 size=2x1
(output main 1)
```
```fuga finding=E-TYP-09@1 size=2x1
(output main (rgb 1.0 0.0 0.0))
```

Ein Raster aus `Int` oder `Bool` und ein Volumen, auch über einen Namen:

```fuga finding=E-TYP-09@1 size=2x1
(output main (generate (rel 1.0) (fn [p] 1)))
```
```fuga finding=E-TYP-09@2 size=2x1
(let [maske (generate (rel 1.0) (fn [p] true))]
  (output main maske))
```
```fuga finding=E-TYP-09@2 size=2x1
(let [feld (generate (rel 1.0) (fn [p] (vec2 1.0 0.0)))]
  (output main feld))
```
```fuga finding=E-TYP-09@1
(output main (generate (vox 1 1 1) (fn [p] 1.0)))
```

Ein Wert auf der GPU ist ein Wert, kein Raster ([[RASTER-49]]):

```fuga finding=E-TYP-09@1 size=2x1
(output main (sample (generate (rel 1.0) (fn [p] 1.0)) (vec2 0.5 0.5)))
```

Zeigt der Text nicht, woraus das Raster ist, hält erst der Lauf an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(output main (reset-when false (generate (rel 1.0) (fn [p] 1))))
```

Eine Farbe, die aus etwas entsteht, das nur die Bibliothek kennt, kann über einem Raster ein Raster sein; darum meldet der Prüfer sie nicht:

```fuga open=library size=2x1
(let [bild (film "wolken.mp4")]
  (output main (over bild (rgb 1.0 0.0 0.0))))
```
```fuga open=library size=2x1
(let [bild (film "wolken.mp4")]
  (output main (over (over bild (rgb 1.0 0.0 0.0)) (rgb 0.0 1.0 0.0))))
```

## Modell

```python
def for_a_picture(sink, value, got, node, t):
    """A raster of Color or Float with two axes; where the text does not show its texels, the run looks at them."""
    def check():
        typ, dims = seen(got, t), shown(value, t.facts) if value is not None else None
        raster = is_raster(typ)
        texel = generated_by(value, t) if raster else None
        if not raster and value is not None and rests_on_unknown(value, t):
            return
        if not (raster or typ == ANY and dims is None) or dims == 3 or texel is not None and texel not in (FLOAT, COLOR, ANY):
            t.report('E-TYP-09', node.line, 'ein Bild-Ausgang nimmt ein Raster aus Color oder Float mit zwei Achsen')
    t.at_end.append(check)


def rests_on_unknown(node, t):
    """Has an argument of this value a type only the library knows? Lifted over it, the value may be a raster."""
    source = bound_expression(node, t.facts) if is_name(node) else node
    if not is_call(source):
        return False
    args = [(a, seen(t.types[a.path], t)) for a in source.items[1:] if a.path in t.types and shown(a, t.facts) is None]
    return any(typ == ANY or not is_raster(typ) and rests_on_unknown(a, t) for a, typ in args)


def generated_by(node, t):
    """The type of the texels, where the text shows the generate or the kind of the texels; None where it does not."""
    source = bound_expression(node, t.facts) if is_name(node) else node
    shown_ = raster_shown(node, t.facts)
    return shown_ and {int: INT, bool: BOOL}.get(shown_[1]) or generated(source, t.facts, t)


def is_a_picture(value):
    return isinstance(value, Raster) and len(value.size) == 2 and isinstance(value.texels[0], (float, Color))


def of_a_picture(islands, name, k, effects):
    """What the checker could not see: the model stops where an output for a picture gets no such raster."""
    for port, value, line in effects:
        if isinstance(port, Shown) and islands.heads.sinks[port].what == 'image' and not is_a_picture(value):
            not_modelled('raster-signatures', f'output {port} in Zeile {line} mit {show_value(value)}')


TAKEN['image'] = for_a_picture
TOLD.append(of_a_picture)
```
