---
type: rule
id: DRAW-18
title: "Mesh ohne oder mit falschem Eckpunkt"
status: decided
diagnostic: E-ZEICHNEN-01
decisions:
  - "[[ADR-0094]]"
implementation: "Den Befund gibt der Prüfer der Typen (`vertex_of` in [[DRAW-07]]); [[DRAW-02]] meldet jeden `E-ZEICHNEN-01`."
---
# DRAW-18 `Mesh` ohne oder mit falschem Eckpunkt

> `Mesh` ohne den Typ des Eckpunkts oder mit einem anderen Eckpunkt ist `E-ZEICHNEN-01`.

Satz N12, aus N3 von [[ADR-0092]] ([[ADR-0094]]):

```fuga finding=E-ZEICHNEN-01@1
(defrecord Form (mesh Mesh))
(nothing)
```

```fuga finding=E-ZEICHNEN-01@1
(mesh [1.0 2.0 3.0])
```

```fuga finding=E-ZEICHNEN-01@1
(defop eins [(g (Mesh Int))] -> Int 1)
(nothing)
```

Mit dem Typ eines Eckpunkts ist es keiner ([[DRAW-17]]):

```fuga clean value=1
(defrecord Form (mesh (Mesh Vec3)))
(defop eins [(g (Mesh Vec2))] -> Int 1)
1
```

## Modell

```python
def bare_mesh(node, t):
    t.report('E-ZEICHNEN-01', node.line, 'Mesh ohne den Typ des Eckpunkts; etwa (Mesh Vec2)')
    return ANY


BARE_TYPES[MESH] = bare_mesh
```
