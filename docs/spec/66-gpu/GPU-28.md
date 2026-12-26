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

Ebenso in einer Methode eines Interface, die der GPU-Körper aufruft; der Fehler steht wie bei einem Operator am Aufruf ([[GPU-23]]):

```fuga finding=E-GPU-03@5 size=2x1
(defrecord S (xs (List Float)))
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell S (hell [s] (sum s.xs)))
(let [s (S :xs [1.0 2.0])]
  (generate (rel 1.0) (fn [p] (hell s))))
```

Der Prüfer nimmt die Instanz für den Typ, der dort steht ([[IFACE-11]]); die für `Float` liest kein solches Feld:

```fuga clean value=2x1[0.25;0.75] size=2x1
(defrecord S (xs (List Float)))
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell S (hell [s] (sum s.xs)))
(instance Hell Float (hell [x] x))
(generate (rel 1.0) (fn [p] (hell p.uv.x)))
```

```fuga finding=E-GPU-03@5 size=2x1
(defrecord S (xs (List Float)))
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell S (hell [s] (sum s.xs)))
(instance Hell Float (hell [x] x))
(let [s (S :xs [1.0 2.0])] (generate (rel 1.0) (fn [p] (hell s))))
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

Holt der Körper die Liste oder die Map mit `match` heraus, auch über weitere Namen, ist es dieser eine Fehler und nicht auch der an der Liste oder der Map ([[GPU-41]]):

```fuga finding=E-GPU-03@4 size=2x1
(defrecord S (xs (Option (List Float))))
(let [s (S :xs (Some [1.0 2.0]))]
  (generate (rel 1.0) (fn [p]
    (match s.xs
      ((None) 0.0)
      ((Some l) (sum l))))))
```

```fuga finding=E-GPU-03@3 size=2x1
(defrecord S (xs (Option (Option (List Float)))))
(let [s (S :xs (Some (Some [1.0 2.0])))]
  (generate (rel 1.0) (fn [p] (let [o s.xs]
    (match o
      ((None) 0.0)
      ((Some m) (match m
        ((None) 0.0)
        ((Some l) (sum l)))))))))
```

```fuga finding=E-GPU-03@3 size=2x1
(defrecord S (m (Option (Map Int Float))))
(let [s (S :m (Some {1 0.5}))]
  (generate (rel 1.0) (fn [p] (match s.m
    ((None) 0.0)
    ((Some m) (or-else (get m 1) 0.0))))))
```

Neben einem Loch genügt es, dass ein anderer Gebrauch zeigt, dass das Feld eine Liste ist ([[TYPE-35]]):

```fuga finding=E-GPU-03@4 unfinished=1 size=2x1
(let [s _]
  (generate (rel 1.0) (fn [p]
    (+ (sum (bounded s.xs 4))
       (sum s.xs)))))
```

`bounded` hilft nur am Feld selbst ([[GPU-70]]); hier liest der Körper das Feld ohne `bounded`:

```fuga finding=E-GPU-03@3 size=2x1
(defrecord S (xs (Option (List Float))))
(let [s (S :xs (Some [1.0 2.0]))]
  (generate (rel 1.0) (fn [p] (match s.xs ((None) 0.0) ((Some l) (sum (bounded l 2)))))))
```

Ein Feld fester Größe daneben ändert an einer Liste von außerhalb nichts ([[GPU-41]]):

```fuga finding=E-GPU-04@3 size=2x1
(defrecord S (n Int))
(let [s (S :n 1) xs [1.0 2.0 3.0]]
  (generate (rel 1.0) (fn [p] (sum (take xs s.n)))))
```

Zwei Namen im Kreis haben ihren Fehler schon:

```fuga finding=E-KAUSAL-01@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps] (let [a b b a] (sum a))))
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
def changes_size(node, t):
    """Is this a field path whose field holds a collection, also in a record in a field (COLL-15)?"""
    return is_field_path(node) and unfixed(t.types.get(node.path, ANY), t, kinds=('List', 'Pool', 'Events', 'Map', 'Curve', 'Mesh', 'Layout')) is not None


@rule('GPU-28')
def field_on_the_gpu(facts):
    """A field path in a GPU body whose field holds a collection."""
    t = typing(facts)
    bodies = gpu_bodies(facts)
    bounded = bounded_lists(facts)
    lines = set()
    for path, typ in t.types.items():
        node = node_at(facts, path)
        if changes_size(node, t):
            if path in bounded and seen(typ, t).name == 'List':                                        # GPU-70
                continue
            lines |= {node.line if line is None else line for place, line in bodies if lies_in(path, place)}
    for line in sorted(lines):
        yield Finding('E-GPU-03', line, 'ein Feld wechselnder Größe im GPU-Körper; Felder fester Größe')
```
