---
type: rule
id: DRAW-87
title: "Ein Feld depth mit :depth true"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-ZEICHNEN-08
---
# DRAW-87 Ein Feld `depth` mit `:depth true`

> Mit `:depth true` ist ein Feld `depth` im Wert von `:fragment` `E-ZEICHNEN-08`.

Satz S4 aus F1 Teil 3 ([[ADR-0104]], ohne Karte; beantwortet [[NR-01]]). Nach [[DRAW-48]] hätte das Ergebnis sonst zwei Felder `depth`:

```fuga finding=E-ZEICHNEN-08@2 size=2x2
(defrecord Lage (depth Float) (farbe Color))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (Lage :depth 1.0 :farbe (rgb 1.0 1.0 1.0))))
```

Mit einem anderen Namen gilt [[DRAW-48]]: Die Tiefe ist 8.0, der Abstand der Kamera ohne Angabe, wo das Dreieck deckt, und 1000.0, ihr `far`, wo nichts deckt ([[CAM-08]], [[DRAW-47]]):

```fuga clean value=2x2[8.0;8.0|8.0;1000.0] size=2x2
(defrecord Lage (tiefe Float) (farbe Color))
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (Lage :tiefe 1.0 :farbe (rgb 1.0 1.0 1.0))))]
  b.depth)
```

Ohne `:depth true` ist ein Feld `depth` ein Feld wie jedes:

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(defrecord Lage (depth Float) (farbe Color))
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Lage :depth 1.0 :farbe (rgb 1.0 1.0 1.0))))]
  b.depth)
```

Wo der Text `:depth true` nicht zeigt, sondern einen Namen, sieht der Prüfer den Befund nicht; dort hält das Modell an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x2
(defrecord Lage (depth Float) (farbe Color))
(let [d true]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth d :fragment (fn [f i] (Lage :depth 1.0 :farbe (rgb 1.0 1.0 1.0)))))
```

## Modell

```python
@rule('DRAW-87')
def field_depth(facts):
    t = typing(facts)
    for node, value in drawn_values(facts):
        if depth_true(node) and is_record(seen(value, t), t) and 'depth' in fields_drawn(value, t):
            yield Finding('E-ZEICHNEN-08', node.line, 'mit :depth true gibt draw das Feld depth selbst; der Wert von :fragment hat schon eines')
```
