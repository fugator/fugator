---
type: rule
id: GPU-28
title: "Feld wechselnder Größe im GPU-Delegate"
status: decided
diagnostic: E-GPU-03
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "`field_on_the_gpu` in GPU-28 liest den Typ jedes Feldpfads in einem GPU-Körper ([[54-types]]); unter `bounded` hält es an [[NR-85]]."
---
# GPU-28 Feld wechselnder Größe im GPU-Delegate

> Ein Feld wechselnder Größe im GPU-Delegate zu lesen ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Feld wechselnder Größe im GPU-Delegate lesen“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 3 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-03`; der Ausweg sind Felder fester Größe (F17). Im Dokument ist es `:color` an `draw-strokes`, das eine Kurve liest; das Modell hält an `draw-strokes`:

```fuga clean open=library
(draw-strokes striche :color (fn [s] (if (< 100.0 (length-of s.curve)) (rgb 1 0 0) s.color)))
```

Ein Feld wechselnder Größe ist ein Feld, dessen Typ eine Liste, ein Pool, Events oder eine Kurve ist ([[DRAW-01]]), auch in einem Record in einem Feld ([[COLL-15]]). Liest der Delegate von `generate` ein solches Feld, meldet das Modell den Fehler, wo er es liest:

```fuga finding=E-GPU-03@3 size=2x1
(defrecord S (xs (List Float)))
(let [s (S :xs [1.0 2.0])]
  (generate (rel 1.0) (fn [p] (sum s.xs))))
```

Ebenso eine Kurve, auch wenn der Delegate sie nur weitergibt:

```fuga finding=E-GPU-03@3 size=2x1
(defrecord S (k (Curve Vec2)) (y Float))
(let [s (S :k (curve [(vec2 1.0 2.0)]) :y 1.0)]
  (generate (rel 1.0) (fn [p] (let [k s.k] s.y))))
```

Ein Feld fester Größe desselben Records darf er lesen, und außerhalb eines GPU-Körpers auch das Feld wechselnder Größe:

```fuga clean value=2x1[1.0;1.0] size=2x1
(defrecord S (xs (List Float)) (y Float))
(let [s (S :xs [1.0 2.0] :y 1.0)]
  (generate (rel 1.0) (fn [p] s.y)))
```

```fuga clean value=2x1[4.0;4.0] size=2x1
(defrecord S (xs (List Float)))
(let [s (S :xs [1.0 2.0])
      r (generate (rel 1.0) (fn [p] 1.0))]
  (+ r (sum s.xs)))
```

## Modell

```python
@rule('GPU-28')
def field_on_the_gpu(facts):
    """A field path in a GPU body whose field holds a collection, also in a record in a field (COLL-15)."""
    t = typing(facts)
    bodies = gpu_bodies(facts)
    bounded = {n.items[1].path for n in facts.notes.get('operations', []) if n.items[0].text == 'bounded' if len(n.items) == 3}
    lines = set()
    for path, typ in t.types.items():
        node = node_at(facts, path)
        if is_field_path(node) and unfixed(typ, t, kinds=('List', 'Pool', 'Events', 'Curve')) is not None:
            found = {node.line if line is None else line for place, line in bodies if lies_in(path, place)}
            if found and path in bounded:
                open_question('NR-85', f'ein Feld wechselnder Größe unter bounded im GPU-Körper in Zeile {node.line}')
            else:
                lines |= found
    for line in sorted(lines):
        yield Finding('E-GPU-03', line, 'ein Feld wechselnder Größe im GPU-Körper; Felder fester Größe')
```
