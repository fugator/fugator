---
type: rule
id: DRAW-88
title: "Ein Wert ohne Namen mit :depth true"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-ZEICHNEN-08
---
# DRAW-88 Ein Wert ohne Namen mit `:depth true`

> Mit `:depth true` ist ein Wert von `:fragment`, der weder eine `Color` noch ein Record ist, `E-ZEICHNEN-08`.

Satz S5 aus F1 Teil 3 ([[ADR-0104]], ohne Karte; beantwortet [[NR-01]]). [[DRAW-48]] nennt die Felder des Ergebnisses nur für eine `Color` und einen Record; eine Zahl hätte dort keinen Namen:

```fuga finding=E-ZEICHNEN-08@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] 1.0))
```

Ebenso ein Wert, den [[DRAW-84]] nicht nennt:

```fuga finding=E-ZEICHNEN-08@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (seconds 1.0)))
```

Wer eine Zahl mit Tiefe zeichnet, gibt ihr in einem Record einen Namen; eine `Color` heißt `color`:

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(defrecord Wert (w Float))
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (Wert :w 1.0)))]
  b.w)
```

```fuga clean value=2x2[8.0;8.0|8.0;1000.0] size=2x2
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  b.depth)
```

Wo der Text `:depth true` nicht zeigt, sondern einen Namen, hält das Modell an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x2
(let [d true]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth d :fragment (fn [f i] 1.0)))
```

## Modell

```python
@rule('DRAW-88')
def value_without_name(facts):
    t = typing(facts)
    for node, value in drawn_values(facts):
        whole = seen(value, t)
        if depth_true(node) and known_type(whole) and whole != COLOR and fields_in(whole, t) is None:
            yield Finding('E-ZEICHNEN-08', node.line, f'mit :depth true braucht der Wert von :fragment einen Namen: eine Color oder einen Record, nicht {show_type(whole)}')
```
