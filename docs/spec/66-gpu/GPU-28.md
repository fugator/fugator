---
type: rule
id: GPU-28
title: "Feld wechselnder Größe im GPU-Delegate"
status: decided
diagnostic: E-GPU-03
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "`field_on_the_gpu` in GPU-28 liest den Typ jedes Feldpfads in einem GPU-Körper ([[54-types]]); eine Liste unter `bounded` lässt es zu ([[GPU-70]])."
---
# GPU-28 Feld wechselnder Größe im GPU-Delegate

> Ein Feld wechselnder Größe im GPU-Delegate zu lesen ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Feld wechselnder Größe im GPU-Delegate lesen“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 3 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-03`; der Ausweg sind Felder fester Größe (F17). Im Dokument ist es `:color` an `draw-strokes`, das eine Kurve liest. Seit [[ADR-0094]] (F6) rechnet `:color` einmal je Strich auf der CPU ([[DRAW-59]]) und ist kein GPU-Körper ([[DRAW-31]]); aus der Kurve rechnen darf es dort ([[GPU-39]]). Der Prüfer meldet nichts:

```fuga clean size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(let [s (Spur :curve (curve [(vec2 0.0 0.0) (vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 1.0 0.0)]) :width 0.5 :color (rgb 1.0 1.0 1.0))]
  (draw-strokes [s] :size (rel 1.0) :color (fn [s] (if (< 0.5 (length-of s.curve)) (rgb 1 0 0) s.color))))
```

Ein GPU-Slot von `draw-strokes` ist `:fragment` ([[DRAW-59]]); liest er die Kurve seines Strichs, ist es dieser Fehler:

```fuga finding=E-GPU-03@3 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(let [s (Spur :curve (curve [(vec2 0.0 0.0) (vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 1.0 0.0)]) :width 0.5 :color (rgb 1.0 1.0 1.0))]
  (draw-strokes [s] :fragment (fn [f i] (let [k i.curve] f.color))))
```

Ein Feld wechselnder Größe ist ein Feld, dessen Typ eine Liste, ein Pool, Events oder eine Kurve ist ([[DRAW-01]]), auch in einem Record in einem Feld, hinter `Some` oder im Payload eines Enums ([[COLL-15]]). Liest der Delegate von `generate` ein solches Feld, meldet das Modell den Fehler, wo er es liest:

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

Ebenso eines, in dessen Record eine Liste steckt, auch wenn der Delegate sie nicht anfasst:

```fuga finding=E-GPU-03@4 size=2x1
(defrecord L (xs (List Float)))
(defrecord M (l L))
(let [m (M :l (L :xs [1.0]))]
  (generate (rel 1.0) (fn [p] (match m.l (x 1.0)))))
```

Und eines, dessen Liste in einem `Option` steckt, auch in zweien, oder im Payload eines eigenen Enums:

```fuga finding=E-GPU-03@3 size=2x1
(defrecord S (xs (Option (Option (List Float)))))
(let [s (S :xs (Some (Some [1.0 2.0])))]
  (generate (rel 1.0) (fn [p] (if (is s.xs None) 1.0 2.0))))
```

```fuga finding=E-GPU-03@4 size=2x1
(defenum Werte (Viele (List Float)) (Keine))
(defrecord S (w Werte))
(let [s (S :w (Viele [1.0 2.0]))]
  (generate (rel 1.0) (fn [p] (if (is s.w Keine) 1.0 2.0))))
```

Holt der Körper die Liste mit `match` heraus, ist es dieser eine Fehler und nicht auch der an der Liste ([[GPU-41]]):

```fuga finding=E-GPU-03@4 size=2x1
(defrecord S (xs (Option (List Float))))
(let [s (S :xs (Some [1.0 2.0]))]
  (generate (rel 1.0) (fn [p]
    (match s.xs
      ((None) 0.0)
      ((Some l) (sum l))))))
```

Steht der `match` außerhalb, liest der Körper kein Feld, sondern die Liste, die der Name im Muster ist:

```fuga finding=E-GPU-04@4 size=2x1
(defrecord S (xs (Option (List Float))))
(let [s (S :xs (Some [1.0 2.0]))]
  (match s.xs
    ((Some l) (generate (rel 1.0) (fn [p] (sum l))))
    ((None) (fill (rel 1.0) 0.0))))
```

Welche Felder der Parameter eines `fn` hat, den niemand aufruft, weiß der Prüfer nicht und meldet nichts:

```fuga clean value=1 size=2x1
(let [f (fn [m] (generate (rel 1.0) (fn [p] (match m.x (y 1.0)))))]
  1)
```

```fuga clean value=1 size=2x1
(let [f (fn [m] (generate (rel 1.0) (fn [p] (let [y m.x] 1.0))))]
  1)
```

Eine Animation als Feld ist ebenso ein Feld wechselnder Größe ([[ANIM-24]], [[ADR-0105]]).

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
        if is_field_path(node) and unfixed(typ, t, kinds=('List', 'Pool', 'Events', 'Map', 'Curve', 'Mesh')) is not None:
            if path in bounded and seen(typ, t).name == 'List':                                        # GPU-70
                continue
            lines |= {node.line if line is None else line for place, line in bodies if lies_in(path, place)}
    for line in sorted(lines):
        yield Finding('E-GPU-03', line, 'ein Feld wechselnder Größe im GPU-Körper; Felder fester Größe')
```
