---
type: rule
id: DRAW-26
title: "Instanzen"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-26 Instanzen

> Mit `:instances xs` zeichnet `draw` die Geometrie einmal je Instanz: je Element einer Liste oder `Seq`, je belegtem Platz eines Pools, je Texel eines Rasters; ohne `:instances` einmal.

Satz N18, aus N11 von [[ADR-0092]] ([[ADR-0094]], P2). Zwei Instanzen, die zweite um 1 nach rechts verschoben ([[DRAW-33]]): Das zweite Dreieck deckt den Rest der oberen Zeile und unten rechts, wie das erste unten links, 6 der 16 Probepunkte.

```pycon
>>> picture('''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
...   :instances [(vec2 0.0 0.0) (vec2 1.0 0.0)] :vertex (fn [v i] (+ v i)) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))''', 2, 2)
'2x2[1.0;1.0|0.375;0.375]'
```

Ein Pool zeichnet je belegtem Platz; der dritte, leere Platz zeichnet nichts, das Bild ist dasselbe:

```pycon
>>> picture('''(let [p (append (pool Float :capacity 3) [0.0 1.0])]
...   (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
...     :instances p :vertex (fn [v i] (+ v (vec2 i 0.0))) :fragment (fn [f i] (rgb 1.0 1.0 1.0))))''', 2, 2)
'2x2[1.0;1.0|0.375;0.375]'
```

`:instances` ist eine Sammlung oder ein Raster:

```fuga finding=E-TYP-07@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances 3 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Auch Events nimmt `draw`, als Liste ihrer Werte ([[COLL-74]]). In Tick 0 liest `main` noch keine, und das Bild ist leer; ab Tick 1 sind es die zwei Instanzen vom Anfang:

```fuga clean value=2x2[0.0;0.0|0.0;0.0],2x2[1.0;1.0|0.375;0.375] size=2x2
(defisland a :tick 60 :out [(e (Events Vec2))]
  (send (vec2 0.0 0.0) -> e) (send (vec2 1.0 0.0) -> e))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
  :instances (port a e) :vertex (fn [v i] (+ v i)) :fragment (fn [f i] 1.0))
```

`i` ist dann der Wert eines Events:

```fuga clean size=2x2
(defop bild [(m (Mesh Vec2)) (e (Events Float))] -> Float (let [b (draw m :instances e :fragment (fn [f i] (rgb i 1.0 1.0)))] 1.0))
1.0
```

```fuga finding=E-TYP-11@2 size=2x2
(defop bild [(m (Mesh Vec2)) (e (Events Float))] -> Float
  (let [b (draw m :instances e :fragment (fn [f i] (rgb i.x 1.0 1.0)))] 1.0))
1.0
```

## Modell

```python
def instance_type(typed, node, t):
    """The i of the slots: an element of the list, the events (COLL-74) or the pool of :instances, the texel of a raster
    (DRAW-28), and (nothing) without (DRAW-29)."""
    if ':instances' not in typed:
        return UNIT_TYPE
    out = t.var(node.line, left=WAITS)

    def check():
        whole = seen(typed[':instances'], t)
        if whole.name in ('List', 'Events', 'Pool', 'Texture', 'Volume'):
            t.becomes(whole.args[0], out, node)
            return
        if whole != ANY:
            t.report('E-TYP-07', t.origin(call_parts(node)[1][':instances']).line, f'{show_type(whole)} ist keine Sammlung')
        t.give_up(out)
    t.known(typed[':instances'], check)
    return out


def instances_of(options, node):
    """The instances in the order of their collection: a list by index, a pool by its filled places, a raster row by
    row (DRAW-27); without :instances the one instance (nothing) (DRAW-29)."""
    if ':instances' not in options:
        return [UNIT]
    xs = options[':instances']
    if isinstance(xs, Raster):
        return list(xs.texels)
    return elements(xs, node)
```
