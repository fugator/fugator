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

Oder mit einem Feld `pos`, das eine Kurve ist, auch eine des Records selbst, der sich damit zugleich selbst enthält ([[TYPE-11]]):

```fuga finding=E-ZEICHNEN-01@1,E-TYP-15@1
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
        if not vertex_named(vertex, t):
            t.report('E-ZEICHNEN-01', node.line, f'{show_type(seen(vertex, t))} ist kein Eckpunkt: Vec2, Vec3 oder ein Record mit pos')
    t.known(vertex, check)


def vertex_built(vertex, node, t):
    """The vertex of a curve or a mesh that this call builds. Where it is a type variable, it is a vertex if each call of
    the defop brings a curve or a mesh of it; else no text says where the finding stands (NR-133)."""
    vertex_of(vertex, node, t)

    def check():
        name = seen(vertex, t)
        if isinstance(name, Con) and name.name[0].islower() and not brought(name.name, node, t):
            leave_open(t.facts, 'NR-133', f'eine Kurve oder ein Mesh über dem Typparameter {name.name} in Zeile {node.line}')
    t.known(vertex, check)


def brought(name, node, t):
    """Has the defop around this call a parameter (k (Curve name)) or (k (Mesh name))? Every call gives it a curve or a
    mesh, and whoever built that one looked at its vertex; a list, an Option or a default may hold none."""
    defop = next((d for d, b in t.facts.notes.get('defops', []) if d.path == node.path[:1]), None)
    return defop is not None and any(text_of(p.items[1]) in (f'({CURVE} {name})', f'({MESH} {name})')
                                     for p in defop_parts(defop)[1] if isinstance(p, Seq) and len(p.items) == 2)


WRITTEN.append(lambda typ, node, t: vertex_of(typ.args[0], node, t) if typ.name in (CURVE, MESH) else None)
```
