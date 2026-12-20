---
type: rule
id: DRAW-23
title: ":size und :into an einem Aufruf"
status: decided
diagnostic: E-ZEICHNEN-02
decisions:
  - "[[ADR-0094]]"
---
# DRAW-23 `:size` und `:into` an einem Aufruf

> `:size` und `:into` an einem Aufruf sind `E-ZEICHNEN-02`.

Satz N16, aus N10 von [[ADR-0092]] ([[ADR-0094]], P7): Mit `:into` gibt das Ziel die Größe. Ebenso an `draw-strokes`, das `:size` und `:into` nimmt wie `draw` ([[DRAW-54]]):

```fuga finding=E-ZEICHNEN-02@3 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]
  (draw m :size (rel 1.0) :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

```fuga finding=E-ZEICHNEN-02@3 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(let [z (draw-strokes (list Spur) :size (rel 1.0))]
  (draw-strokes [(Spur :curve (curve [(vec2 0.0 0.0) (vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 1.0 0.0)]) :width 0.5 :color (rgb 1.0 1.0 1.0))] :size (rel 1.0) :into z))
```

Auch `picture` ([[76-camera]]) zeigt dann kein Bild, sondern den Befund:

```pycon
>>> picture('''(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
...       z (draw m :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
...   (draw m :size (rel 1.0) :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))''', 2, 2)
'E-ZEICHNEN-02'
```

Mit einem von beiden ist es keiner:

```fuga clean size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :size (rel 1.0) :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]
  (size-of (draw m :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0)))))
```

## Modell

```python
@rule('DRAW-23')
def size_and_into(facts):
    for node in calls_of(facts, lambda head: head in ('draw', 'draw-strokes')):
        parts = call_parts(node)
        if parts is not None and ':size' in parts[1] and ':into' in parts[1]:
            yield Finding('E-ZEICHNEN-02', node.line, ':size und :into an einem Aufruf; mit :into gibt das Ziel die Größe')
```
