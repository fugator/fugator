---
type: rule
id: DRAW-56
title: "Was draw-strokes liest"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-56 Was `draw-strokes` liest

> `draw-strokes` liest von einem Element `curve`, eine Kurve, `width`, eine `Float`, `color`, eine `Color`, und, wenn es das gibt, `id`.

Satz N39a, aus N30 von [[ADR-0092]] ([[ADR-0094]], Karte K4). Ein Feld vom falschen Typ ist ein Fehler im Typ; `id` hat jeden Typ, der sich mit `=` vergleichen lässt, und ohne `id` ist jedes Element ein eigener Strich ([[DRAW-58]]):

```fuga finding=E-TYP-09@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Int) (color Color))
(draw-strokes [(Spur :curve (curve (list Vec2)) :width 1 :color (rgb 1.0 1.0 1.0))])
```

```fuga finding=E-TYP-09@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes [(Spur :curve (curve (list Vec2)) :width 1.0 :color (rgb 1.0 1.0 1.0))] :width (fn [s] true))
```

```fuga clean size=2x2
(defrecord Spur (id Int) (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes [(Spur :id 1 :curve (curve (list Vec2)) :width 1.0 :color (rgb 1.0 1.0 1.0))])
```

Ein Feld `pose` liest `draw-strokes` ebenso, wenn es das gibt ([[POSE-22]], [[ADR-0105]]).

## Modell

Die Typen nimmt der Prüfer aus dem Slot, der das Element bekommt, sonst, sobald er den Typ des Elements kennt, aus dessen Feld gleichen Namens. Den Typ des Eckpunkts der Kurve merkt er sich für [[DRAW-57]] und [[DRAW-64]].

```python
def type_stroke_fields(typed, element, vertex, node, t):
    wants = {'curve': Con(CURVE, (vertex,)), 'width': FLOAT, 'color': COLOR, 'id': t.var(node.line)}
    for name, want in wants.items():
        if ':' + name in typed:
            t.expect(fn_type([element], want), typed[':' + name], node.line, f':{name} von draw-strokes')

    def check():
        whole = seen(element, t)
        fields = t.facts.notes['fields'].get(whole.name, {}) if is_record(whole, t) else {}
        for name, want in wants.items():
            if ':' + name not in typed and name in fields:
                t.expect(want, fields[name], node.line, f'das Feld {name} des Elements von draw-strokes')
    t.known(element, check)
```
