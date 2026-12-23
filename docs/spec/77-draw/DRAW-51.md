---
type: rule
id: DRAW-51
title: ":depth true mit :into ohne Feld depth"
status: decided
diagnostic: E-ZEICHNEN-07
decisions:
  - "[[ADR-0094]]"
---
# DRAW-51 `:depth true` mit `:into` ohne Feld depth

> `:depth true` mit `:into` auf ein Ziel ohne Feld `depth` ist `E-ZEICHNEN-07`.

Satz N35d ([[ADR-0094]]). Der Prüfer sieht das Ziel, wo der Text es zeigt: ein `draw` oder `draw-strokes`, auch über einen Namen, den ein `let` daran bindet, oder ein `generate`. Ein Raster aus `Color` hat kein Feld `depth`:

```fuga finding=E-ZEICHNEN-07@3 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (draw m :into z :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

```fuga finding=E-ZEICHNEN-07@2,E-ZEICHNEN-08@2 size=2x2
(let [z (generate (rel 1.0) (fn [p] 0.5))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

Das Raster aus `generate` hat `Float` als Texel; eine Farbe passt nicht hinein, und das ist seit [[ADR-0104]] dazu `E-ZEICHNEN-08` ([[DRAW-93]]).

Mit `:depth true` am ersten `draw` hat das Ziel das Feld:

```fuga clean size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (draw m :into z :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

Ein `draw` mit `:into` hat die Felder seines Ziels ([[DRAW-91]]); der Prüfer folgt ihm:

```fuga clean size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
      y (draw m :into z :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]
  (draw m :into y :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

```fuga finding=E-ZEICHNEN-07@4 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
      y (draw m :into z :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]
  (draw m :into y :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

Im Kreis folgt er nicht; dort bleibt es beim Befund für den Kreis ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@2 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      y (draw m :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
      z (draw m :into y :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]
  (draw m :into z :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

Wo der Text das Ziel nicht zeigt, etwa hinter einem zweiten `let` oder wo `:depth` erst im Lauf `true` oder `false` wird, meldet der Prüfer nichts; fehlt dem Ziel im Lauf das Feld, hält das Modell an ([[DRAW-22]]):

```fuga clean open=raster-signatures size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (let [y (draw m :fragment (fn [f i] (rgb 1.0 1.0 1.0)))] y)]
  (draw m :depth true :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

```fuga clean open=raster-signatures size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :depth (< 2.0 1.0) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (draw m :depth true :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

Es zählt das Ziel an `:into`, kein anderes `draw` im Programm, auch wenn dessen Ziel ein Feld `depth` hat:

```fuga finding=E-ZEICHNEN-07@5 size=2x2
(defrecord Tief (depth Float) (color Color))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      t (draw m :fragment (fn [f i] (Tief :depth 1.0 :color (rgb 1.0 1.0 1.0))))
      z (draw m :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (draw m :into z :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

Ist das `draw` an `:into` selbst falsch geschrieben, zeigt der Text kein Ziel, und es bleibt bei dessen Befund ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@2 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])]
  (draw m :into (draw m :depth) :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

## Modell

```python
@rule('DRAW-51')
def into_without_depth(facts):
    t = typing(facts)
    for node in calls_of(facts, lambda head: head in ('draw', 'draw-strokes')):
        parts = call_parts(node)
        depth = None if parts is None else parts[1].get(':depth')
        if depth is not None and text_of(depth) == 'true' and ':into' in parts[1] and has_depth(parts[1][':into'], facts, t) is False:
            yield Finding('E-ZEICHNEN-07', node.line, ':depth true mit :into auf ein Ziel ohne Feld depth')


def has_depth(z, facts, t, seen=()):
    """Has the target the text shows here a field depth? None where the text does not show it."""
    e = bound_expression(z, facts) if is_name(z) else as_read(z, facts)
    head = None if e is None or e.path in seen else built_in(e, facts)
    if head == 'generate':
        return False
    if head not in ('draw', 'draw-strokes') or call_parts(e) is None:
        return None
    depth = call_parts(e)[1].get(':depth')
    if depth is not None and text_of(depth) not in ('true', 'false'):
        return None
    if depth is not None and text_of(depth) == 'true':
        return True
    if ':into' in call_parts(e)[1]:                       # the target has the fields of z (DRAW-91)
        return has_depth(call_parts(e)[1][':into'], facts, t, seen + (e.path,))
    value = next((v for n, v in drawn_values(facts) if n is e), None)
    return None if value is None else 'depth' in fields_drawn(value, t)
```
