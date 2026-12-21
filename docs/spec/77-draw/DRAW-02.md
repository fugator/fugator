---
type: rule
id: DRAW-02
title: "Curve ohne Eckpunkt"
status: decided
diagnostic: E-ZEICHNEN-01
decisions:
  - "[[ADR-0092]]"
---
# DRAW-02 `Curve` ohne Eckpunkt

> `Curve` ohne den Typ des Eckpunkts ist `E-ZEICHNEN-01`.

Satz N3, verengt im Nachtrag vom 19.12.2026, 13:25 UTC ([[ADR-0092]]). An der Stelle eines Typs ([[TYPE-08]]), in einem Feld wie in einer Signatur:

```fuga finding=E-ZEICHNEN-01@1
(defrecord Spur (k Curve))
(nothing)
```

```fuga finding=E-ZEICHNEN-01@1
(defop eins [(k Curve)] -> Int 1)
(eins (curve [(vec2 0.0 0.0)]))
```

Auch wenn das Feld selbst `curve` heißt, und mit Klammern, aber ohne Eckpunkt:

```fuga finding=E-ZEICHNEN-01@1
(defrecord Spur (curve Curve))
(nothing)
```

```fuga finding=E-ZEICHNEN-01@1
(defrecord Spur (k (Curve)))
(nothing)
```

Mit dem Typ des Eckpunkts ist es keiner:

```fuga clean value=()
(defrecord Spur (k (Curve Vec2)))
(nothing)
```

## Modell

```python
def bare_curve(node, t):
    t.report('E-ZEICHNEN-01', node.line, 'Curve ohne den Typ des Eckpunkts; etwa (Curve Vec2)')
    return ANY


BARE_TYPES[CURVE] = bare_curve


@rule('DRAW-02')
def curve_without_vertex(facts):
    return typed_findings(facts, 'E-ZEICHNEN-01')
```
