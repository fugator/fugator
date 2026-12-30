---
type: rule
id: MODEL-29
title: "Die Farbe eines Teils"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-29 Die Farbe eines Teils

> `color` ist die Grundfarbe des Materials, ohne Material Weiß, und mit einem Bild die Farbe, mit der es malgenommen wird.

Satz N29 ([[ADR-0200]]). Ein Bild trägt meist die Farben und `color` ist Weiß; mit einer anderen Farbe ist die Figur getönt. Rot mal ein Grau von 0.5:

```fuga clean value=0.5
(let [t (Part :mesh (mesh (list Corner)) :bind (list Pose) :color (rgb 1.0 0.0 0.0) :image 0)
      c (* t.color (rgb 0.5 0.5 0.5))]
  c.r)
```

```pycon
>>> colour_of((1.0, 0.0, 0.0, 1.0)), colour_of(None)
((1.0, 0.0, 0.0, 1.0), (1.0, 1.0, 1.0, 1.0))
```

## Modell

```python
def colour_of(material):
    """The colour of a part; material: the base colour of its material in the file, None where it has none."""
    return (1.0, 1.0, 1.0, 1.0) if material is None else material
```
