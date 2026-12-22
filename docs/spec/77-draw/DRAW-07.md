---
type: rule
id: DRAW-07
title: "Curve mit einem anderen Eckpunkt"
status: decided
diagnostic: E-ZEICHNEN-01
decisions:
  - "[[ADR-0094]]"
implementation: "Den Befund gibt der Prüfer der Typen; [[DRAW-02]] meldet jeden `E-ZEICHNEN-01`."
---
# DRAW-07 `Curve` mit einem anderen Eckpunkt

> `Curve` mit einem anderen Eckpunkt ist `E-ZEICHNEN-01`.

Satz N50 ([[ADR-0094]]); ohne den Typ des Eckpunkts sagt es [[DRAW-02]]. Eine Zahl ist kein Eckpunkt, auch nicht in einer Liste, aus der `curve` baut:

```fuga finding=E-ZEICHNEN-01@1
(curve [1.0 2.0 3.0 4.0])
```

```fuga finding=E-ZEICHNEN-01@1
(curve [3 1 2])
```

An der Stelle eines Typs, in einem Feld wie in einer Signatur:

```fuga finding=E-ZEICHNEN-01@1
(defrecord Spur (curve (Curve Int)))
(nothing)
```

Ein Record ohne ein Feld `pos`, auch mit einem Feld vom Typ `Vec2` unter anderem Namen:

```fuga finding=E-ZEICHNEN-01@2
(defrecord Q (p Vec2) (n Int))
(defop eins [(k (Curve Q))] -> Int 1)
1
```

Oder mit einem Feld `pos`, das eine Kurve ist, auch eine des Records selbst:

```fuga finding=E-ZEICHNEN-01@1
(defrecord P (pos (Curve P)))
1
```

Mit dem Feld `pos` ist derselbe Record ein Eckpunkt ([[DRAW-06]]):

```fuga clean value=1
(defrecord Q (pos Vec2) (n Int))
(defop eins [(k (Curve Q))] -> Int 1)
1
```

## Modell

```python
def vertex_of(vertex, node, t):
    """The vertex of a curve or a mesh, once its type is known: another is E-ZEICHNEN-01 (DRAW-07, DRAW-18)."""
    def check():
        if from_the_call(vertex, node, t) is False:
            leave_open(t.facts, 'NR-133', f'eine Kurve oder ein Mesh über dem Typparameter {show_type(seen(vertex, t))} in Zeile {node.line}')
        elif not vertex_named(vertex, t):
            t.report('E-ZEICHNEN-01', node.line, f'{show_type(seen(vertex, t))} ist kein Eckpunkt: Vec2, Vec3 oder ein Record mit pos')
    t.known(vertex, check)


def from_the_call(vertex, node, t):
    """Does an argument bring the vertex that this type variable of a defop stands for, as (Curve v) or (Mesh v) at a
    parameter (DRAW-06)? None where it is no type variable of a defop (NR-133)."""
    name = seen(vertex, t)
    defop = next((d for d, b in t.facts.notes.get('defops', []) if d.path == node.path[:1]), None)
    if defop is None or not isinstance(name, Con) or not name.name[0].islower():
        return None
    return any(brings_vertex(p, name.name) for p in defop_parts(defop)[1])


def brings_vertex(node, name):
    """Does (Curve name) or (Mesh name) stand somewhere in this parameter?"""
    if is_call(node) and node.items[0].text in (CURVE, MESH) and [i.text for i in node.items[1:]] == [name]:
        return True
    return any(brings_vertex(i, name) for i in getattr(node, 'items', ()))


WRITTEN.append(lambda typ, node, t: vertex_of(typ.args[0], node, t) if typ.name in (CURVE, MESH) else None)
```
