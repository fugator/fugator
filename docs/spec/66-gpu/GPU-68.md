---
type: rule
id: GPU-68
title: "Eine Textur pro Element bleibt erlaubt, mit Warnung"
status: decided
source: "E12"
diagnostic: W-KOSTEN-01
decisions:
  - "[[ADR-0058]]"
---
# GPU-68 Eine Textur pro Element bleibt erlaubt, mit Warnung

> Textur pro Element bleibt erlaubt, mit Warnung W03.

Der Satz aus E12, wörtlich ([[ADR-0058]], Z1.59); W03 ist der Fall des Warnungskorpus, sein Code `W-KOSTEN-01`. Eine Textur je Element im Körper eines `for-each` über eine Liste, an der Stelle, die sie anlegt:

```fuga finding=W-KOSTEN-01@2 value=[2x1[1.0;1.0]|2x1[2.0;2.0]] size=2x1
(for-each [x [1.0 2.0]]
  (generate (rel 1.0) (fn [p] x)))
```

Ebenso, wenn eine Kette sie anlegt ([[DEFOP-31]]):

```fuga finding=W-KOSTEN-01@2
(for-each [x [1.0 2.0]]
  (|> (vox 2 1 1) (generate (fn [p] x)) (mean :else 0.0)))
```

`draw` legt ebenso eine Textur an ([[DRAW-22]], [[ADR-0094]]):

```fuga finding=W-KOSTEN-01@2 size=2x2
(for-each [x [1.0 2.0]]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb x 0.0 0.0))))
```

Ein Wert mit null Dimensionen je Element kostet keine Textur, auch wenn eine Textur außerhalb ihn rechnet:

```fuga clean value=[gpu[1.0]|gpu[2.0]] size=2x1
(let [m (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0)]
  (for-each [x [1.0 2.0]] (* m x)))
```

Über einen Pool auf der GPU ist der Körper selbst ein GPU-Körper ([[GPU-05]]); dort gibt es die Warnung nicht. Ein Raster im Körper ist dort `E-GPU-04` ([[GPU-83]]):

```fuga finding=E-GPU-04@2 size=2x1
(for-each [x (append (pool Float :capacity 2) [1.0 2.0])]
  (* x (sum (generate (rel 1.0) (fn [p] 1.0)))))
```

```fuga finding=E-GPU-04@2 size=2x1
(for-each [x (do (pool Float :capacity 2))]
  (* x (sum (generate (rel 1.0) (fn [p] 1.0)))))
```

In einem `defop` mit einer Typvariablen sagt erst der Aufruf, ob es eine Textur ist ([[GPU-80]]), auch über einen zweiten `defop`:

```fuga finding=W-KOSTEN-01@1 value=2 size=2x1
(defop halb [(xs (List t))] -> (List t) :where [(Lerp t)] (for-each [x xs] (mix x x 0.5)))
(defop vor [(xs (List u))] -> (List u) :where [(Lerp u)] (halb xs))
(let [r (fill (rel 1.0) 1.0)] (count (vor [r r])))
```

```fuga clean value=2
(defop halb [(xs (List t))] -> (List t) :where [(Lerp t)] (for-each [x xs] (mix x x 0.5)))
(count (halb [1.0 2.0]))
```

## Modell

```python
def raster_there(node, facts):
    """Is this a texture or a volume, by its own type or by what a call of the defop around it gives (GPU-80)?"""
    typ = final_type(node, typing(facts))
    return any(shape(there) in RASTERS[1:] for there in [typ] + [given for given, calls in at_calls(typ, node.path, facts)])


@rule('GPU-68')
def texture_per_element(facts):
    lines = set()
    for node in facts.notes.get('for-eachs', []):
        if 'gpu-pool' in pools_in_each(node, facts):
            continue
        for body in each_parts(node)[2]:
            todo = [body]
            while todo:
                part = todo.pop()
                if isinstance(part, Seq):
                    todo += part.items
                    if is_call(part) and raster_there(part, facts):
                        lines.add(part.line)
    for line in sorted(lines):
        yield Finding('W-KOSTEN-01', line, 'eine Textur je Element kostet')
```
