---
type: chapter
title: "Kurve und over"
status: draft
date: 2026-12-20
needs:
  - "[[73-library]]"
---
# Kurve und `over`

Das Kapitel bringt aus dem Paket „Kurve, Id und Zufall“ ([[ADR-0092]]) die Kurve als Wert und `over`. Wie eine Kurve zwischen ihren Eckpunkten läuft, welche Eckpunkte sie haben kann, `Mesh`, `draw` und `draw-strokes` bringt das Paket „Zeichnen in 3D“; bis dahin rechnet kein Operator aus einer Kurve, und an jedem, der es täte, hält das Modell an (Kasten `library` in [[20-expressions]]).

Eine Kurve zeigt sich als `curve` und die Liste ihrer Eckpunkte, `curve[(0.0 0.0)|(1.0 1.0)]` (T2 in [[ADR-0092]]).

Welche Typen Eckpunkte einer Kurve sind, sagt N2, und N2 gehört dem Paket „Zeichnen in 3D“ ([[ADR-0092]], Nachtrag vom 19.12.2026, 13:25 UTC). Bis es entschieden ist, nimmt das Modell die Eckpunkte, die N2 in seinem letzten Wortlaut nennt, `Vec2`, `Vec3` und Records mit einem Feld `pos` von einem dieser Typen, und hält an jedem anderen an:

> [!missing] curve-vertices
> Welche Typen Eckpunkte einer Kurve sind (N2, Paket „Zeichnen in 3D“, Issue #281). Das Modell nimmt `Vec2`, `Vec3` und Records mit einem Feld `pos` von einem dieser Typen und hält an jedem anderen Eckpunkt an.

```fuga clean open=curve-vertices
(curve [3 1 2])
```

```fuga clean open=curve-vertices
(defrecord Spur (k (Curve Float)))
(nothing)
```

Ein Record ohne ein Feld `pos`, auch mit einem Feld vom Typ `Vec2` unter anderem Namen:

```fuga clean open=curve-vertices
(defrecord Q (p Vec2) (n Int))
(defop eins [(k (Curve Q))] -> Int 1)
1
```

```fuga clean value=1
(defrecord Punkt (pos Vec3) (druck Float))
(defop eins [(k (Curve Punkt))] -> Int 1)
(eins (curve [(Punkt :pos (vec3 0.0 0.0 1.0) :druck 1.0)]))
```

Ein Typparameter steht für den Eckpunkt, den der Aufruf bringt:

```fuga clean value=1
(defop eins [(k (Curve t))] -> Int 1)
(eins (curve [(vec2 0.0 0.0)]))
```

```python
@dataclass(frozen=True)
class Curve:
    """A curve: its vertices in their order (DRAW-03)."""
    vertices: tuple

    def __str__(self):
        return 'curve' + str(Items(self.vertices))


CURVE = 'Curve'
library_calls('curve', 'over')


def vertex_named(typ, t):
    """Whether a type is a vertex the last wording of N2 names, or stands for one a call brings (a type variable)."""
    typ = seen(typ, t)
    if typ == ANY or typ in (VEC2, VEC3) or isinstance(typ, Con) and typ.name[0].islower():
        return True
    if is_record(typ, t):                                  # from its definition: a signature may come before the fields are typed
        return any(f.text == 'pos' and seen(type_from(written, t), t) in (VEC2, VEC3)
                   for f, written, options in defined_in(t.facts).records[typ.name][1])
    return False


def vertex_of(vertex, node, t):
    """The vertex of a curve, once its type is known: one N2 does not name yet stops (box curve-vertices)."""
    def check():
        if not vertex_named(vertex, t):
            leave_open(t.facts, 'curve-vertices', f'eine Kurve aus {show_type(seen(vertex, t))} in Zeile {node.line}')
    t.known(vertex, check)


WRITTEN.append(lambda typ, node, t: vertex_of(typ.args[0], node, t) if typ.name == CURVE else None)
```

## Die Kurve

![[DRAW-01]]

![[DRAW-02]]

![[DRAW-03]]

![[DRAW-04]]

## `over`

![[DRAW-05]]
