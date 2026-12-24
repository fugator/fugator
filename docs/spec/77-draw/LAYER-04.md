---
type: rule
id: LAYER-04
title: "Ein Feld mit einem Probepunkt zeigt :replace im Text"
status: proposed
diagnostic: E-ZEICHNEN-03
decisions:
  - "[[ADR-0150]]"
---
# LAYER-04 Ein Feld mit einem Probepunkt zeigt `:replace` im Text

> Zeigt der Text bei einem Feld mit einem einzigen Probepunkt nicht, dass hinter `:blend` `:replace` steht, ist es `E-ZEICHNEN-03`.

Satz K2 ([[ADR-0150]]), die Antwort auf [[NR-151]]. Einen einzigen Probepunkt haben ein Feld aus `Int`, `Bool` oder einem Enum ([[DRAW-44]]) und eines aus `IVec2` oder `IVec3` ([[DRAW-98]]); für sie gibt es nur diese eine Art. Was ein Aufruf gibt, zeigt der Text nicht, auch wenn im Lauf `:replace` herauskäme:

```fuga finding=E-ZEICHNEN-03@2 size=2x2
(let [art (fn [k] k)]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend (art :replace) :fragment (fn [f i] 3)))
```

```fuga clean value=2x2[3;0|0;0] size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] 3))
```

Was der Text zeigt, liest der Prüfer wie hinter `:resize` ([[RASTER-78]]): durch einen Namen, den ein `let` bindet, und in jedem Zweig eines `if` oder `match`:

```fuga clean value=2x2[3;0|0;0] size=2x2
(let [art :replace]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend (if (= 1 1) art :replace) :fragment (fn [f i] 3)))
```

```fuga finding=E-ZEICHNEN-03@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend (if (= 1 1) :replace :over) :fragment (fn [f i] 3))
```

Bei einem Feld aus `Float` geht jede Art, und erst der Lauf sagt sie ([[DRAW-96]]). Ein Loch ist kein Fehler:

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(let [art (fn [k] k)]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend (art :replace) :fragment (fn [f i] 1.0)))
```

```fuga clean open=holes size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend _ :fragment (fn [f i] 3))
```

## Modell

```python
@rule('LAYER-04')
def replace_shown(facts):
    for node, ones in with_one_probe(facts):
        blend = call_parts(node)[1].get(':blend')
        if blend_shown(node, facts) is None and not is_blank(blend) and any(v is None or text_of(v) != ':replace' for v in values_shown(blend, facts)):
            yield Finding('E-ZEICHNEN-03', node.line, f'der Text zeigt nicht, dass hinter :blend :replace steht; {ones[0] or "das Raster"} hat einen Probepunkt')
```
