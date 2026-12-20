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

Eine Kurve zeigt sich als `curve` und die Liste ihrer Eckpunkte, `curve[1|2|3]` (T2 in [[ADR-0092]]).

```python
@dataclass(frozen=True)
class Curve:
    """A curve: its vertices in their order (DRAW-03)."""
    vertices: tuple

    def __str__(self):
        return 'curve' + str(Items(self.vertices))


CURVE = 'Curve'
library_calls('curve', 'over')
```

## Die Kurve

![[DRAW-01]]

![[DRAW-02]]

![[DRAW-03]]

![[DRAW-04]]

## `over`

![[DRAW-05]]
