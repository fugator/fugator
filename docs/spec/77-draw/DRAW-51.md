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

Auch hinter einem zweiten `let` kennt der Prüfer die Felder des Ziels aus seinem Typ; wo hinter `:depth` nicht `true` oder `false` steht, ist das der Fehler ([[LAYER-03]]):

```fuga finding=E-ZEICHNEN-07@3 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (let [y (draw m :fragment (fn [f i] (rgb 1.0 1.0 1.0)))] y)]
  (draw m :depth true :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

```fuga finding=E-ZEICHNEN-07@2 size=2x2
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

Hat ein Raster aus Records das Feld ([[DRAW-91]]), geht es; eine Tiefe ist eine `Float`, und ein Feld `depth` mit einem anderen Typ ist keine ([[DRAW-49]]):

```fuga clean value=2x2[7.0;8.0|7.0;8.5] size=2x2
(defrecord Tief (depth Float) (color Color))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (generate (rel 1.0) (fn [p] (Tief :depth (if (< p.uv.x 0.5) 7.0 8.5) :color (rgb 0.0 0.0 0.0))))
      y (draw m :into z :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  y.depth)
```

```fuga finding=E-ZEICHNEN-07@4 size=2x2
(defrecord Anders (depth Vec2) (color Color))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :fragment (fn [f i] (Anders :depth (vec2 1.0 1.0) :color (rgb 1.0 1.0 1.0))))]
  (draw m :into z :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

## Modell

```python
@rule('DRAW-51')
def into_without_depth(facts):
    t = typing(facts)
    for node in calls_of(facts, lambda head: head in ('draw', 'draw-strokes')):
        parts = call_parts(node)
        depth = None if parts is None else parts[1].get(':depth')
        target = None if depth is None or ':into' not in parts[1] else target_shown(parts[1][':into'], facts, t)
        if target not in (None, ANY) and depth_true(node) and not (isinstance(target, dict) and target.get('depth') in (FLOAT, ANY)):
            yield Finding('E-ZEICHNEN-07', node.line, ':depth true mit :into auf ein Ziel ohne Feld depth')
```
