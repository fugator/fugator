---
type: rule
id: SWAP-25
title: "Was zur Struktur gehört"
status: proposed
source: "korpus/befunde.md W8 Regel 4"
---
# SWAP-25 Was zur Struktur gehört

> Dazu gehören Typen, Größen, Kapazitäten und Obergrenzen (`:capacity`, `:max`, Tiefe von `history`), Takte, Schrittzahlen, die Wahl einer Variante, Ausdrücke in `:key`, Namen und Pfade von Host-Zustand (`Stored`, Geräte) und alles, was die Menge der Pipelines bestimmt.

Aus W8 Regel 4, Satz 3. In den Beispielen stellt der Swap zwei Formen oder Aufrufe um, die sich in einer solchen Angabe unterscheiden, und jede findet ihren Zustand wieder; ohne diesen Unterschied sähen sie gleich aus, und es gälte die Reihenfolge ([[SWAP-05]]). Eine Kapazität:

```fuga clean value=0,0,-1,2,3
(defrecord Teil (x Int))
(- (let [ps (append (prev ps (pool Teil :capacity 2 :domain :cpu)) [(Teil :x 1)])] (count ps))
   (let [ps (append (prev ps (pool Teil :capacity 5 :domain :cpu)) [(Teil :x 1)])] (count ps)))
;; === swap 3
(defrecord Teil (x Int))
(- (let [ps (append (prev ps (pool Teil :capacity 5 :domain :cpu)) [(Teil :x 1)])] (count ps))
   (let [ps (append (prev ps (pool Teil :capacity 2 :domain :cpu)) [(Teil :x 1)])] (count ps)))
```

Eine Schrittzahl; das erste `let` zählt mit `range 1` in Einerschritten, das zweite mit `range 10` in Zehnerschritten:

```fuga clean value=-9,-18,-27,36,45,54
(- (let [n (+ (prev n 0) (count (range 1)))] n)
   (let [n (+ (prev n 0) (count (range 10)))] n))
;; === swap 3
(- (let [n (+ (prev n 0) (count (range 10)))] n)
   (let [n (+ (prev n 0) (count (range 1)))] n))
```

Nur die Zahl der Schritte gehört dazu. Was ein `iterate` in jedem Schritt rechnet, ist Wert: Hier tauschen 1 und 10 im `fn` die Plätze, das zählt nicht, und es gilt die Reihenfolge ([[SWAP-05]]):

```fuga clean value=-9,-18,-27,-18,-9,0
(- (let [n (+ (prev n 0) (iterate 0 1 (fn [s i] (+ s 1))))] n)
   (let [n (+ (prev n 0) (iterate 0 1 (fn [s i] (+ s 10))))] n))
;; === swap 3
(- (let [n (+ (prev n 0) (iterate 0 1 (fn [s i] (+ s 10))))] n)
   (let [n (+ (prev n 0) (iterate 0 1 (fn [s i] (+ s 1))))] n))
```

Eine Obergrenze; die 1 und die 10 davor sind Werte:

```fuga clean value=-9,-18,-27,36,45,54
(- (let [n (+ (prev n 0) (* 1 (count (range 1 :max 2))))] n)
   (let [n (+ (prev n 0) (* 10 (count (range 1 :max 5))))] n))
;; === swap 3
(- (let [n (+ (prev n 0) (* 10 (count (range 1 :max 5))))] n)
   (let [n (+ (prev n 0) (* 1 (count (range 1 :max 2))))] n))
```

Ein Ausdruck in `:key`. Fände das erste `for-each` in Fassung B das erste in A, hätten seine Elemente andere Schlüssel, und ihr Zustand wäre verloren ([[SWAP-07]]):

```fuga clean value=-18,-36,-54,72,90,108
(- (sum (for-each [x [1 2] :key (* 10 x)] (let [n (+ (prev n 0) 1)] n)))
   (sum (for-each [x [1 2] :key (* 20 x)] (let [n (+ (prev n 0) 10)] n))))
;; === swap 3
(- (sum (for-each [x [1 2] :key (* 20 x)] (let [n (+ (prev n 0) 10)] n)))
   (sum (for-each [x [1 2] :key (* 10 x)] (let [n (+ (prev n 0) 1)] n))))
```

Eine Größe:

```fuga clean value=-9,-18,-27,36,45,54 size=2x2
(defop bild [(k Float) (d Int)] -> Int
  (let [n (+ (prev n 0) d)
        r (generate (rel k) (fn [p] 0.0))]
    n))
(- (bild 1.0 1) (bild 0.5 10))
;; === swap 3
(defop bild [(k Float) (d Int)] -> Int
  (let [n (+ (prev n 0) d)
        r (generate (rel k) (fn [p] 0.0))]
    n))
(- (bild 0.5 10) (bild 1.0 1))
```

```fuga clean value=-9,-18,-27,36,45,54 size=2x2
(- (let [n (+ (prev n 0) 1) r (generate (pixels 2 1) (fn [p] 0.0))] n)
   (let [n (+ (prev n 0) 10) r (generate (pixels 1 2) (fn [p] 0.0))] n))
;; === swap 3
(- (let [n (+ (prev n 0) 10) r (generate (pixels 1 2) (fn [p] 0.0))] n)
   (let [n (+ (prev n 0) 1) r (generate (pixels 2 1) (fn [p] 0.0))] n))
```

Die Wahl einer Variante: Mit `:depth true` ergibt `draw` einen Record, sonst ein Raster ([[DRAW-48]]):

```fuga clean value=-9,-18,-27,36,45,54 size=2x2
(- (let [n (+ (prev n 0) 1) r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))] n)
   (let [n (+ (prev n 0) 10) r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth false :fragment (fn [f i] (rgb 1.0 1.0 1.0)))] n))
;; === swap 3
(- (let [n (+ (prev n 0) 10) r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth false :fragment (fn [f i] (rgb 1.0 1.0 1.0)))] n)
   (let [n (+ (prev n 0) 1) r (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))] n))
```

Ein Typ; `1` ist ein `Int`, `1.0` ein `Float`, und der Swap findet jeden Aufruf wieder, obwohl sonst nur Wert-Literale sie unterscheiden ([[SWAP-27]]):

```fuga clean value=-9,-18,-27,36,45,54
(defop zaehl [(x a) (d Int)] -> Int (let [n (+ (prev n 0) d)] n))
(- (zaehl 1 1) (zaehl 1.0 10))
;; === swap 3
(defop zaehl [(x a) (d Int)] -> Int (let [n (+ (prev n 0) d)] n))
(- (zaehl 1.0 10) (zaehl 1 1))
```

Ob `:octaves` von `fbm` eine Schrittzahl ist ([[MATH-39]]), sagt der Satz nicht ausdrücklich. Das Modell hält an, wo die Zuordnung davon abhängt (Kasten `structure` in [[69-swap]]):

```fuga clean open=structure ticks=4
(- (let [n (+ (prev n 0) 1) r (fbm (vec2 0.3 0.7) :octaves 1)] n)
   (let [n (+ (prev n 0) 10) r (fbm (vec2 0.3 0.7) :octaves 12)] n))
;; === swap 3
(- (let [n (+ (prev n 0) 10) r (fbm (vec2 0.3 0.7) :octaves 12)] n)
   (let [n (+ (prev n 0) 1) r (fbm (vec2 0.3 0.7) :octaves 1)] n))
```

Ebenso, wie viele Elemente `take`, `take-last` und `drop-last` geben. In einer Liste, die eine Zelle hält, ist die Zahl eine Obergrenze, in einer Rechnung ohne Zustand ein Wert, und das Modell unterscheidet beides nicht:

```fuga clean open=structure ticks=4
(- (let [h (take-last (append (prev h (list Int)) [1]) 2)] (count h))
   (let [h (take-last (append (prev h (list Int)) [1]) 5)] (count h)))
;; === swap 3
(- (let [h (take-last (append (prev h (list Int)) [1]) 5)] (count h))
   (let [h (take-last (append (prev h (list Int)) [1]) 2)] (count h)))
```

Was der Satz außerdem nennt, steht nicht als Literal in einer Form, die der Swap vergleicht: Takte, der Name eines `Stored` und eines Geräts stehen in Deklarationen. Was die Menge der Pipelines bestimmt, etwa ein `fn` oder ein Schlüsselwort, ist kein Literal und zählt im Vergleich immer mit. `history` kennt das Modell nicht (Kasten `library`).

## Modell

```python
FIXING = (':capacity', ':max', ':depth')              # what they name is a capacity, an upper bound or a variant
MEASURES = ('rel', 'pixels', 'vox')                   # the forms of a size
LENGTHS = ('take', 'take-last', 'drop-last')          # the forms that say how many elements


def fixing(side):
    """The expressions at the places of structure that a form of the library names, and everything in a :key."""
    found = []
    for node in side.nodes.values():
        head = built_in(node, side.facts)
        if head == 'for-each':
            options = each_parts(node)[1]
        elif head and call_parts(node):
            args, options = call_parts(node)
            found += [options[w] for w in FIXING if w in options]
            found += args if head in MEASURES else args[COUNTS[head]:][:1] if head in COUNTS else ()
        else:
            continue
        found += inside(options[':key']) if ':key' in options else ()
    return found


def doubtful(side):
    """The expressions at places that may be of structure: the octaves of an fbm, and how many elements one of LENGTHS
    gives."""
    found = []
    for node in side.nodes.values():
        head = built_in(node, side.facts)
        if head in LENGTHS:
            found += node.items[2:]
        elif head == 'fbm':
            found += [v for w, v in call_parts(node)[1].items() if w == ':octaves']
    return found
```
