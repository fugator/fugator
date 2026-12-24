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

Die neue Größe gilt, bis ein Bild in ihr in die Zelle gekommen ist. Hier liest nur jeder dritte Tick das vorige Bild, und bis dahin hält das `every-when` das alte, und mit seinem nächsten Lauf wird es umgerechnet:

```fuga clean value=2x1[1.25;1.75],2x1[1.25;1.75],2x1[2.25;2.75],2x1[2.25;2.75],2x1[2.25;2.75],1x1[3.5],1x1[3.5],1x1[3.5],1x1[4.5] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 3) 0) (+ 1.0 (prev b (generate (rel 1.0) (fn [p] p.uv.x)))))]
  b)
;; === swap 4
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 3) 0) (+ 1.0 (prev b (generate (rel 0.5) (fn [p] p.uv.x)))))]
  b)
```

Liest das `prev` in jedem Tick und kommt trotzdem kein neues Bild in die Zelle, wird jedes Mal umgerechnet:

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 9) (generate (rel 1.0) (fn [p] p.uv.x)))]
  (prev b (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0) 1)
      b (every-when (= t 9) (generate (rel 1.0) (fn [p] p.uv.x)))]
  (prev b (fill (rel 0.5) 0.0)))
```

Danach ist es wieder wie ohne Swap: Hat der Startwert später in einem Tick eine andere Größe, bleibt das Bild, wie es ist:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],1x1[0.5],1x1[0.5],1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (prev s (if (< t 5) (fill (rel 0.5) 0.0) (fill (pixels 1 2) 0.0)))]
  s)
```

Was ein `try` mit `:hold` hält, hat ebenfalls einen Startwert, den hinter `:hold`, und wird mit ihm umgerechnet. Hier misslingt das Bild vom dritten bis zum fünften Tick:

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[1.0;1.0],2x1[1.0;1.0],1x1[1.0],1x1[1.0] size=2x1
(let [t (+ (prev t 0) 1)]
  (try (if (and (> t 2) (< t 6)) (raise "x") (fill (rel 1.0) 1.0)) :hold (fill (rel 1.0) 0.0)))
;; === swap 4
(let [t (+ (prev t 0) 1)]
  (try (if (and (> t 2) (< t 6)) (raise "x") (fill (rel 0.5) 1.0)) :hold (fill (rel 0.5) 0.0)))
```

Ein Operator mit Zustand, der über ein Bild rechnet, beginnt mit dessen erstem Wert ([[STATE-25]]). Ändert der Swap die Größe dort, rechnet er in der neuen weiter, `smooth` mit seinem Stand und `delay` mit den Bildern, die noch unterwegs sind:

```fuga clean value=2x1[1.0;1.0],2x1[1.1535181999206543;1.1535181999206543],2x1[1.4369869232177734;1.4369869232177734],1x1[1.830456256866455] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (smooth (fill (rel 1.0) t) 0.1))
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)]
  (smooth (fill (rel 0.5) t) 0.1))
```

```fuga clean value=2x1[1.25;1.75],2x1[1.25;1.75],2x1[1.25;1.75],2x1[2.25;2.75],1x1[3.5],1x1[4.5] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (delay (generate (rel 1.0) (fn [p] (+ t p.uv.x))) 0.03))
;; === swap 4
(let [t (+ (prev t 0.0) 1.0)]
  (delay (generate (rel 0.5) (fn [p] (+ t p.uv.x))) 0.03))
```

Ist das Bild fest, weil es einen Weg in die Logik hat ([[SWAP-59]]), ist ein kleineres ein Verlust („kleineres Raster“, E17 Regel 9) und braucht `confirm`; ohne läuft Fassung A weiter:

```fuga clean value=0.0,2.0,6.0,12.0,20.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

```fuga clean value=0.0,2.0,6.0,9.0,13.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2 confirm
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

Ob es kleiner wird, sagt die Bezugsgröße, die der Lauf gerade hat, auch nach einem anderen Swap und nach einem Neustart:

```fuga clean value=0.0,2.0,6.0,0.0,2.0,6.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === restart 3
;; === swap 5
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

Größer darf es ohne werden, außer mit `:resize :reset`, das alles verwirft; dort läuft wieder Fassung A weiter:

```fuga clean value=0.0,1.0,3.0,9.0,17.0 size=2x1
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

```fuga clean value=0.0,1.0,3.0,6.0,10.0 size=2x1
(let [s (+ (prev s (fill (rel 0.5) 0.0) :resize :reset) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [s (+ (prev s (fill (rel 1.0) 0.0) :resize :reset) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

Ein Record ist ein Wert der CPU, auch einer mit einem Bild ([[SWAP-58]]). Sein Bild wird ebenso umgerechnet, kleiner aber nur mit `confirm`:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (Lage :bild (prev s.bild (generate (rel 1.0) (fn [p] p.uv.x))) :n 1)]
  s.bild)
;; === swap 2
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (Lage :bild (prev s.bild (generate (rel 0.5) (fn [p] p.uv.x))) :n 1)]
  s.bild)
```

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],1x1[0.5] size=2x1
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (Lage :bild (prev s.bild (generate (rel 1.0) (fn [p] p.uv.x))) :n 1)]
  s.bild)
;; === swap 2 confirm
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
;; === swap 2 confirm
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (prev s (Lage :bild (generate (pixels 2 1) (fn [p] p.uv.x)) :n 1))
      u s
      v (prev u (Lage :bild (fill (pixels 1 1) 0.0) :n 1))]
  v.bild)
```

Ohne `confirm` hält das Modell beim letzten Programm an. Ob das Bild kleiner wird, muss es vor dem Swap wissen, und im Startwert eines ganzen Records folgt es der Größe nicht (Kasten `gpu-state`):

```fuga clean open=gpu-state size=2x1 ticks=4
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (prev s (Lage :bild (generate (rel 1.0) (fn [p] p.uv.x)) :n 1))]
  s.bild)
;; === swap 2
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (prev s (Lage :bild (generate (pixels 2 1) (fn [p] p.uv.x)) :n 1))]
  s.bild)
```

Die Größe der Bilder in einer Liste kennt es auch mit `confirm` nicht, wenn sich darin eine ändern kann:

```fuga clean open=gpu-state size=2x1 ticks=4
(let [bilder (prev bilder [(fill (rel 1.0) 1.0)])]
  (count bilder))
;; === swap 2 confirm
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

Und wenn ein Operator mit Zustand über eine Rückkopplung rechnet, deren Größe der Swap ändert:

```fuga clean open=gpu-state size=2x1 ticks=4
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  (smooth s 0.1))
;; === swap 2
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)]
  (smooth s 0.1))
```

## Modell

`size_text` schreibt die Größe eines Rasters im Startwert als Text, soweit es ihr folgt. Ist er in beiden Fassungen gleich, hat der Swap an der Größe nichts geändert. Sonst merkt sich `sizes_before` zu der Zelle die Texte der alten Größen, denn erst im Tick steht die Bezugsgröße fest: Bis ein Bild in der neuen Größe in die Zelle gekommen ist, vergleicht `after_swap` bei jedem Lesen die beiden und rechnet um. Kann das Modell der alten Größe nicht folgen, hält es dort an, wenn das Bild in der Zelle eine andere hat als der neue Startwert. Ob ein festes Bild kleiner wird, fragt `gets_smaller` schon beim Swap, mit der Bezugsgröße aus dem Lauf.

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


def begins_with(cell, side):
    """The expressions a cell begins with: the start value of each prev that reads it, at an operator with state its first argument."""
    if cell[1] in CELL_TYPES:
        return side.nodes[site(cell)].items[1:2]
    return [side.nodes[p.place].items[2] for p in side.facts.notes.get('prevs', [])
            if p.place == site(cell) or p.target and p.target.binding and names_cell(cell, [p.target.binding], side)]


def start_sizes(cell, side):
    """The texts of the sizes in what a cell begins with."""
    return {size_text(node, calls_around(cell), side) for node in begins_with(cell, side)}


def sizes_before(value, cell, there, p, waits):
    """The sizes in what a cell began with, if it holds a raster and the swap may give that another size; those of before an
    earlier swap where no raster of the new size has come into the cell since. None where they stay."""
    was, read = waits.get(cell, ((), True))
    was = start_sizes(cell, p.a) if read else was
    return was if was != start_sizes(there, p.b) and any(isinstance(v, Raster) and v.size for v in contents(value)) else None


def measured(text, run):
    """The size that a text of size_text names, in texels; None where it no longer computes."""
    trees = [] if UNTRACED in text else read(text)
    return evaluate(trees[0], Env({}, {}), replace(run, types=types_of(trees))).dims if trees else None


def gets_smaller(value, there, side, size):
    """Would a raster of this value lose something at the size its cell begins with in B: texels, or with :reset everything?"""
    anew = {n.items[2].path for n in side.facts.notes.get('resizes', []) if text_of(n.items[4]) == ':reset'}
    for node in begins_with(there, side):
        dims = measured(size_text(node, calls_around(there), side), Run({}, {}, size=size))
        for v in contents(value):
            if not isinstance(v, Raster) or not v.size or v.size == dims:
                continue
            if dims is None:
                raise Unspecified('gpu-state', f'ob das Bild in Zeile {node.line} kleiner wird')
            if node.path in anew or any(now < before for now, before in zip(dims, v.size)):
                return True
    return False


def listed(value):
    """Does a raster stand in this value where the size of a start value names none for it, as in a list?"""
    if hasattr(value, 'fields'):
        return any(listed(v) for name, v in value.fields)
    return not isinstance(value, Raster) and any(isinstance(v, Raster) and v.size for v in contents(value))


def sized_as(held, start, resize):
    """What a cell holds, each raster at the size it has in this start value; an operator with state may hold several values."""
    return tuple(sized_as(v, start, resize) for v in held) if isinstance(held, tuple) else held_anew(held, start, resize)


def after_swap(held, cell, begins, node, run, resize=None):
    """What a form reads from its cell: after a swap that changed the size in what the cell begins with, each raster at the size
    it has there now (RASTER-77), until one of that size has come into the cell."""
    waits = run.island.islands and run.island.islands.resized.get(run.island.name, {}).get(cell)
    if not waits or node.path in waits[1]:
        return held
    start = begins()
    if isinstance(start, NoValue):
        raise Missing(start)
    if listed(start):
        raise Unspecified('gpu-state', f'welche Größe die Bilder in der Zelle in Zeile {node.line} nach dem Swap haben')
    before, anew = [measured(text, run) for text in waits[0]], sized_as(held, start, resize)
    if isinstance(start, Raster) and before == [start.size]:
        anew = held
    elif anew != held and (len(before) != 1 or None in before or not isinstance(start, Raster)):
        raise Unspecified('gpu-state', f'ob der Swap die Größe in Zeile {node.line} ändert')
    if anew == held:
        waits[1].add(node.path)
    return anew


def reading_after_swap(original):
    def eval_prev(node, env, run):
        return after_swap(original(node, env, run), cell_of(node, env), lambda: tried(evaluate, node.items[2], env, run), node, run, resize_of(node))
    return eval_prev


def resize_of(node):
    return text_of(node.items[4]) if without_resize(node) is not node else None


FORMS['prev'] = reading_after_swap(FORMS['prev'])
```
