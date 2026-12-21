---
type: rule
id: DRAW-45
title: "draw nur auf oberster Ebene"
status: decided
diagnostic: E-ZEICHNEN-04
decisions:
  - "[[ADR-0094]]"
---
# DRAW-45 `draw` nur auf oberster Ebene

> `draw` steht nur auf oberster Ebene; in einem GPU-Körper ist es `E-ZEICHNEN-04`.

Satz N32, aus N26 von [[ADR-0092]] ([[ADR-0094]]; E12: „Nur auf oberster Ebene.“). Oberste Ebene heißt außerhalb jedes GPU-Körpers ([[GPU-07]]). Im Delegate von `generate`, auch über einen Operator, den er aufruft; dort am Aufruf ([[GPU-23]]). Die Liste, die das Mesh trägt, ist dort zudem `E-GPU-04` ([[GPU-29]]): Ein Mesh legt man im GPU-Körper nicht an, und eingefangen ist es `E-GPU-03` ([[GPU-24]]).

```fuga finding=E-GPU-04@2,E-ZEICHNEN-04@2 size=2x2
(defop bild [(x Float)] -> Float (let [b (draw (mesh (list Vec2)) :fragment (fn [f i] (rgb x x x)))] x))
(generate (rel 1.0) (fn [p] (bild p.uv.x)))
```

Auf oberster Ebene aufgerufen geht derselbe Operator:

```fuga clean value=0.5 size=2x2
(defop bild [(x Float)] -> Float (let [b (draw (mesh (list Vec2)) :fragment (fn [f i] (rgb x x x)))] x))
(bild 0.5)
```

Für `draw-strokes` sagt der Satz nichts; in einem GPU-Körper hält das Modell dort an ([[NR-02]]). Die Liste darin ist auch hier `E-GPU-04`; die Sitzung zeigt nur, was diese Regel sagt:

```pycon
>>> facts = gather(read('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (defop bild [(x Float)] -> Float (let [b (draw-strokes (list Spur))] x))
... (generate (rel 1.0) (fn [p] (bild p.uv.x)))'''))
>>> facts.size = (2, 2)
>>> [(f.code, f.line) for f in RULES['DRAW-45'](facts)], facts.undetermined
([], ['NR-02: draw-strokes in Zeile 2 in einem GPU-Körper'])
```

## Modell

```python
@rule('DRAW-45')
def draw_on_top(facts):
    bodies = gpu_bodies(facts)
    for node in calls_of(facts, lambda head: head == 'draw'):
        for line in reported(node, bodies):
            yield Finding('E-ZEICHNEN-04', line, 'draw steht nur auf oberster Ebene, nicht in einem GPU-Körper')
    for node in calls_of(facts, lambda head: head == 'draw-strokes'):
        if reported(node, bodies):
            leave_open(facts, 'NR-02', f'draw-strokes in Zeile {node.line} in einem GPU-Körper')
```
