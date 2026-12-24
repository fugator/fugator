---
type: rule
id: LETTER-39
title: "Nur auf oberster Ebene"
status: decided
decisions:
  - "[[ADR-0161]]"
diagnostic: E-ZEICHNEN-04
---
# LETTER-39 Nur auf oberster Ebene

> `draw-text`, `text` und `hud` stehen nur auf oberster Ebene; in einem GPU-Körper sind sie `E-ZEICHNEN-04`.

Satz N39 zu Karte K1 ([[ADR-0161]]), wie `draw` und `draw-strokes` ([[DRAW-45]], [[DRAW-90]]). Das `Layout` im GPU-Körper ist `E-GPU-03`, der Text dort `E-GPU-04`:

```fuga finding=E-ZEICHNEN-04@2,E-GPU-03@2 size=4x2
(let [l (layout "a")]
  (generate (rel 1.0) (fn [p] (let [t (draw-text l)] 1.0))))
```

```fuga finding=E-ZEICHNEN-04@1,E-GPU-04@1 size=4x2
(generate (rel 1.0) (fn [p] (let [t (text "a")] 1.0)))
```

```fuga finding=E-ZEICHNEN-04@3,E-GPU-04@3 size=4x2
(defop zeile [(b (Texture Color))] -> Float (let [h (hud b "a")] 1.0))
(let [b (text "a")]
  (generate (rel 1.0) (fn [p] (zeile b))))
```

Das Bild eines Texts liest ein GPU-Körper wie jedes andere:

```fuga clean value=1 size=4x2
(let [b (text "a")
      g (generate (rel 1.0) (fn [p] (sample b p.uv)))]
  1)
```

## Modell

```python
@rule('LETTER-39')
def text_on_top(facts):
    bodies = gpu_bodies(facts)
    for node in calls_of(facts, lambda head: head in ('draw-text', 'text', 'hud')):
        for line in reported(node, bodies):
            yield Finding('E-ZEICHNEN-04', line, f'{node.items[0].text} steht nur auf oberster Ebene, nicht in einem GPU-Körper')
```
