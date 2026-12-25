---
type: rule
id: LAYER-03
title: "Hinter :depth steht im Text true oder false"
status: proposed
diagnostic: E-ZEICHNEN-07
decisions:
  - "[[ADR-0150]]"
---
# LAYER-03 Hinter `:depth` steht im Text `true` oder `false`

> Steht hinter `:depth` an `draw` oder `draw-strokes` im Text nicht `true` oder `false`, ist es `E-ZEICHNEN-07`.

Satz K1 ([[ADR-0150]]), die Antwort auf [[NR-150]]. Ob ein Bild eine Tiefe hat, sagt, welchen Typ `draw` gibt ([[DRAW-48]]), und der steht vor dem Lauf fest ([[TYPE-01]]):

```fuga finding=E-ZEICHNEN-07@2 size=2x2
(let [tief (= 1 1)]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth tief :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

```fuga clean value=2x2[8.0;8.0|8.0;1000.0] size=2x2
(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0)))]
  z.depth)
```

Auch ein Name zählt nicht als Text, an den ein `let` das `true` bindet, und an `draw-strokes` gilt dasselbe:

```fuga finding=E-ZEICHNEN-07@2 size=2x2
(let [d true]
  (draw-strokes [(curve [(vec2 -1.0 0.0) (vec2 1.0 0.0)])] :depth d :curve (fn [s] s) :width (fn [s] 1.0) :color (fn [s] (rgb 1.0 0.0 0.0))))
```

Der Befund steht in der Zeile des Ausdrucks hinter `:depth`. Welchen Typ das `draw` hat, ist dann offen, und daneben folgt kein zweiter ([[TYPE-36]]):

```fuga finding=E-ZEICHNEN-07@2 size=2x2
(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
          :depth (not true)
          :fragment (fn [f i] (rgb 1.0 0.0 0.0)))]
  z.farbe)
```

Ein Loch ist kein Fehler:

```fuga clean value=_ unfinished=1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth _ :fragment (fn [f i] (rgb 1.0 0.0 0.0)))
```

Wer im Lauf zwischen beiden wählen will, schreibt ein `if` mit zwei `draw`, dessen Zweige denselben Typ haben:

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      rot (fn [f i] (rgb 1.0 0.0 0.0))
      tief (= 1 1)
      z (if tief
          (let [y (draw m :depth true :fragment rot)] y.color)
          (draw m :fragment rot))]
  z.r)
```

## Modell

```python
@rule('LAYER-03')
def depth_in_the_text(facts):
    for node in calls_of(facts, lambda head: head in ('draw', 'draw-strokes')):
        depth = (call_parts(node) or ((), {}))[1].get(':depth')
        if depth is not None and not (text_of(depth) in ('true', 'false') or is_blank(depth)):
            yield Finding('E-ZEICHNEN-07', depth.line, f'hinter :depth steht true oder false, nicht {text_of(depth)}')
```
