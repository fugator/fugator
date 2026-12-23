---
type: rule
id: DRAW-19
title: "mesh"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-19 `mesh`

> `(mesh xs)` ist das Mesh, in dem je drei aufeinanderfolgende Eckpunkte der Liste `xs` ein Dreieck sind.

Satz N13a ([[ADR-0094]], P1). Sechs Eckpunkte sind zwei Dreiecke:

```pycon
>>> triangles(['a', 'b', 'c', 'd', 'e', 'f'])
[('a', 'b', 'c'), ('d', 'e', 'f')]
```

`xs` ist eine Liste, und `mesh` nimmt ein Argument ([[DEFOP-34]]); was der Eckpunkt ist, legt die Liste fest:

```fuga finding=E-AUFRUF-01@1
(mesh [(vec2 0.0 0.0)] [(vec2 1.0 1.0)])
```

```fuga finding=E-TYP-01@1
(let [g (mesh [])] 1)
```

Einen Wert auf der GPU sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]); wo er keine Liste ist, hält das Modell beim Rechnen an:

```fuga clean open=raster-signatures
(mesh (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

## Modell

```python
@typer('mesh')
def type_mesh(node, t):
    def typed(args):
        vertex = t.var(node.line)
        t.expect(list_type(vertex), args[0], node.items[1], 'mesh')
        vertex_built(vertex, node, t)
        return Con(MESH, (vertex,))
    return library_typed('mesh', node, t, 1, 1, typed)


@form('mesh')
def eval_mesh(node, env, run):
    (xs,) = library_values('mesh', node, env, run)
    return Mesh(tuple(elements(xs, node)))


def triangles(vertices):
    """Each three vertices one after the other; one or two left at the end belong to none (DRAW-20)."""
    return [tuple(vertices[i:i + 3]) for i in range(0, len(vertices) - 2, 3)]
```
