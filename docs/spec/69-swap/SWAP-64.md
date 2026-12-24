---
type: rule
id: SWAP-64
title: "Ein Bild in einer neuen Größe"
status: interpretation
source: "Auslegung von E17 Regel 10 („Größe eines Rasters wird umgerechnet … Gilt auch ohne Swap bei geänderter Bezugsgröße“) mit [[RASTER-77]]"
---
# SWAP-64 Ein Bild in einer neuen Größe

> Gibt ein Swap einem Raster im Startwert einer Zelle eine andere Größe, liest `prev` das Raster der Zelle danach in dieser Größe.

E17 Regel 10 rechnet die Größe eines Rasters beim Swap um; welche Größe die neue ist, sagt [[RASTER-77]] nur für eine geänderte Bezugsgröße: die im Startwert in diesem Tick. Hier gilt dasselbe für eine Größe, die der Swap im Text ändert. Umgerechnet wird wie dort ([[RASTER-58]]). Aus einem Bild mit halber Auflösung wird eines mit voller, bei 4 × 1:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],4x1[0.25;0.375;0.625;0.75],4x1[0.25;0.375;0.625;0.75] size=4x1
(let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  s)
```

`:resize` gilt auch hier ([[RASTER-71]], [[RASTER-72]]):

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],4x1[0.25;0.25;0.75;0.75] size=4x1
(let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize :nearest)]
  s)
```

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],4x1[0.125;0.375;0.625;0.875] size=4x1
(let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize :reset)]
  s)
```

Ein Nachbild wird kleiner und leuchtet weiter nach. Die Größe steht hier an einem Namen, wie bei einem Startwert, den mehrere brauchen:

```fuga clean value=2x1[1.0;1.0],2x1[1.5;1.5],1x1[1.75] size=2x1
(let [leer (fill (rel 1.0) 0.0)
      s (+ (* 0.5 (prev s leer)) (fill (size-of leer) 1.0))]
  s)
;; === swap 2
(let [leer (fill (rel 0.5) 0.0)
      s (+ (* 0.5 (prev s leer)) (fill (size-of leer) 1.0))]
  s)
```

Lässt der Swap die Größe im Startwert, wie sie ist, bleibt auch die in der Zelle, selbst wenn beide verschieden sind. Hier ist der Startwert ein einziger Texel, und der Swap ändert nur seinen Wert:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (pixels 1 1) 0.0)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (pixels 1 1) 0.5)))]
  s)
```

Dieselbe Größe, anders geschrieben, ist keine andere:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (pixels 1 1) 0.0)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (rel 0.5) 0.0)))]
  s)
```

Liest kein `prev` die Zelle gleich nach dem Swap, wird das Bild umgerechnet, sobald eines sie liest:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],1x1[0.0],1x1[0.0],1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (< t 5)
    (fill (pixels 1 1) 0.0)
    (let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))] s)))
```

Scheitert der Startwert in dem Tick, steht die Größe noch nicht fest, und der Wert fehlt; im nächsten ist er da:

```fuga finding=W-HINWEIS-30@6 value=2x1[0.25;0.75],2x1[0.25;0.75],_,1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (prev s (if (= t 3) (raise "x") (generate (rel 0.5) (fn [p] p.uv.x))))]
  s)
```

Es geht um die Zelle, nicht um das Bild. Hier hält `u` dasselbe Bild wie `s`; der Swap schreibt nur die Größe von `s` anders, und `u` behält seine, obwohl sein Startwert ein einziger Texel ist:

```fuga clean value=1x1[0.0],2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))
      u s]
  (prev u (fill (pixels 1 1) 0.0)))
;; === swap 2
(let [s (prev s (generate (pixels 2 1) (fn [p] p.uv.x)))
      u s]
  (prev u (fill (pixels 1 1) 0.0)))
```

Für ein Bild in einem Record gilt dasselbe:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],1x1[0.5] size=2x1
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (Lage :bild (prev s.bild (generate (rel 1.0) (fn [p] p.uv.x))) :n 1)]
  s.bild)
;; === swap 2
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (Lage :bild (prev s.bild (generate (rel 0.5) (fn [p] p.uv.x))) :n 1)]
  s.bild)
```

```fuga clean value=1x1[0.0],2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (prev s (Lage :bild (generate (rel 1.0) (fn [p] p.uv.x)) :n 1))
      u s
      v (prev u (Lage :bild (fill (pixels 1 1) 0.0) :n 1))]
  v.bild)
;; === swap 2
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (prev s (Lage :bild (generate (pixels 2 1) (fn [p] p.uv.x)) :n 1))
      u s
      v (prev u (Lage :bild (fill (pixels 1 1) 0.0) :n 1))]
  v.bild)
```

Ist erst ein Record oder eine Liste mit Bildern der Startwert, rechnet das Modell nicht um. Es hält an, wenn sich darin eine Größe ändern kann (Kasten `gpu-state`):

```fuga clean open=gpu-state size=2x1 ticks=4
(let [bilder (prev bilder [(fill (rel 1.0) 1.0)])]
  (count bilder))
;; === swap 2
(let [bilder (prev bilder [(fill (rel 0.5) 1.0)])]
  (count bilder))
```

Ebenso, wenn erst der Tick sagt, welche Größe der Startwert in der alten Fassung gehabt hätte, und das Bild in der Zelle eine andere hat als der neue:

```fuga clean open=gpu-state size=2x1 ticks=4
(let [t (+ (prev t 0) 1)
      start (if (< t 99) (fill (pixels 1 1) 0.0) (fill (rel 1.0) 0.0))
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s start))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      start (if (< t 99) (fill (pixels 1 2) 0.0) (fill (rel 1.0) 0.0))
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s start))]
  s)
```

Und wenn zwei `prev` die Zelle lesen und ihr Startwert nicht dieselbe Größe hatte:

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@5 open=gpu-state size=2x1 ticks=4
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  [s (prev s (fill (rel 0.5) 0.0))])
;; === swap 2
(let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))]
  [s (prev s (fill (rel 0.5) 0.0))])
```

## Modell

`size_text` schreibt die Größe eines Rasters im Startwert als Text, soweit es ihr folgt. Ist er in beiden Fassungen gleich, hat der Swap an der Größe nichts geändert. Sonst legt der Swap das Raster als `Unsized` in die Zelle, mit dem alten Text, denn erst im Tick steht die Bezugsgröße fest; das nächste `prev` vergleicht die beiden Größen und rechnet um. Kann das Modell der alten Größe nicht folgen, hält es dort an, wenn das Raster in der Zelle eine andere Größe hat als der neue Startwert.

```python
def size_text(node, calls, side):
    """The size of the raster that an expression in an instance gives, as a text; one that no longer computes (UNTRACED) where
    the model does not follow it."""
    node, calls = origin(node, calls, side)
    head = built_in(node, side.facts)
    if head in ('generate', 'fill', 'size-of'):
        return size_text(node.items[1], calls, side)
    if head in MEASURES:
        return f"({' '.join([head] + [traced(n, calls, side) for n in node.items[1:]])})"
    return traced(node, calls, side)


def start_sizes(cell, side):
    """The texts of the sizes in the start value of each prev that reads a cell."""
    return {size_text(side.nodes[p.place].items[2], calls_around(cell), side) for p in side.facts.notes.get('prevs', [])
            if p.place == site(cell) or p.target and p.target.binding and names_cell(cell, [p.target.binding], side)}


@dataclass(frozen=True)
class Unsized(Raster):
    """A raster that a swap leaves in a cell whose start value may have another size in B, until a prev reads it, with the
    texts of the sizes it had in A."""
    was: tuple = ()


def unsized(value, cell, there, p):
    """What a cell of B takes over of a value with rasters."""
    was, now = start_sizes(cell, p.a), start_sizes(there, p.b)
    if was == now or not any(isinstance(v, Raster) and v.size for v in contents(value)):
        return value
    if isinstance(value, Raster):
        return Unsized(value.size, value.texels, value.was if isinstance(value, Unsized) else tuple(sorted(was)))
    if hasattr(value, 'fields'):
        return replace(value, fields=tuple((name, unsized(v, cell, there, p)) for name, v in value.fields))
    raise Unspecified('gpu-state', f'welche Größe die Bilder in der Zelle in Zeile {p.a.nodes[site(cell)].line} nach dem Swap haben')


def as_it_was(value):
    """The value without what a swap left to do."""
    if isinstance(value, Unsized):
        return Raster(value.size, value.texels)
    return replace(value, fields=tuple((name, as_it_was(v)) for name, v in value.fields)) if hasattr(value, 'fields') else value


def sized_anew(original):
    """A prev that finds a raster of before a swap reads it at the size it has in its start value now, if the swap changed that."""
    def eval_prev(node, env, run):
        held = original(node, env, run)
        texts = next((v.was for v in contents(held) if isinstance(v, Unsized)), None)
        if texts is None:
            return held
        held, start = as_it_was(held), tried(evaluate, node.items[2], env, run)
        before = None
        if len(texts) == 1 and UNTRACED not in texts[0]:
            trees = read(texts[0])
            before = evaluate(trees[0], Env({}, {}), replace(run, types=types_of(trees)))
        if isinstance(start, NoValue):
            raise Missing(start)
        if before and isinstance(start, Raster):
            return held if start.size == before.dims else held_anew(held, start, resize_of(node))
        if held_anew(held, start) != held:
            raise Unspecified('gpu-state', f'ob der Swap die Größe im Startwert des prev in Zeile {node.line} ändert')
        return held
    return eval_prev


def resize_of(node):
    return text_of(node.items[4]) if without_resize(node) is not node else None


FORMS['prev'] = sized_anew(FORMS['prev'])
```
