---
type: rule
id: INCR-17
title: "Was über eine Sammlung läuft"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 15"
---
# INCR-17 Was über eine Sammlung läuft

> Auf der CPU ist nichts klein, was über eine Sammlung läuft.

Der vierte Satz von kern 7 Nr. 15, wörtlich ([[ADR-0085]]). Über eine Sammlung laufen `for-each` und jeder Operator über Sammlungen aus [[64-collections]], auch wo er eine baut, und eine Liste als Literal (P8). Ebenso laufen über eine Sammlung `take`, `take-last`, `drop-last`, `find`, `find-last`, `remove-where`, `update-where` und `flatten` ([[73-library]]), `merge` ([[EACH-33]]), `retain` ([[FADE-41]]) und, was aus einer Liste etwas zum Zeichnen baut, `curve`, `fit-curve` und `mesh` ([[77-draw]]). `draw-strokes` zeichnet je Element einen Strich ([[DRAW-54]]), und `draw` nennt F2, Antwort A, bei dem, was nicht feste Arbeit je Texel ist. `first` und `last` nehmen ein Element und laufen nicht über die Liste. Aus dem Paket „Text und Daten“ kommen dazu, was über einen Text läuft oder einen baut ([[82-text]]), und was über eine Liste oder eine Map läuft oder eine baut ([[85-data]]). Aus „Schrift und Stereo“ kommen `layout`, `text` und `hud` dazu, die über einen Text laufen, und `draw-text`, das je Element einen zeichnet ([[96-lettering]]). Ein `for-each` ist nicht klein, auch wenn sein Körper klein ist ([[INCR-06]]):

```fuga clean value=2,2,2,2
(let [xs (range 3)]
  (count (filter xs (fn [x] (< 0 x)))))
```

```pycon
>>> report('(let [xs (range 3)] (count (filter xs (fn [x] (< 0 x)))))')
L S S S  (range 3)
L S S S  (count (filter xs (fn [x] (< 0 x))))
L S S S  (filter xs (fn [x] (< 0 x)))
```

```pycon
>>> report('(let [xs (range 3) n (+ (prev n 0) 1)] (+ n (or-else (first (take xs 2)) 0)))')
L S S S  (range 3)
L S S S  (take xs 2)
```

```pycon
>>> report('(hud (draw-text (layout "a")) "b")', size=(4, 2))
L S S S  (hud (draw-text (layout "a")) "b")
L S S S  (draw-text (layout "a"))
L S S S  (layout "a")
```

Heißt ein eigener Operator wie eine dieser Formen, meint der Name ihn, und er ist klein, wenn sein Körper es ist ([[INCR-18]]):

```pycon
>>> report('(defop sum [(x Float)] -> Float x)\n(sum 1.0)')
```

Auch `anim` und `fit-anim` laufen über eine Liste, die der Schlüssel, und bauen daraus eine Animation ([[ANIM-05]], [[ANIM-16]]):

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n(let [xs (list (Wert :t (seconds 0) :v 1.0))] '
>>> report(wert + '(anim xs))')
L S S S  (list (Wert :t (seconds 0) :v 1.0))
L S S S  (anim xs)
>>> report(wert + '(fit-anim xs :tolerance 0.1))')
L S S S  (list (Wert :t (seconds 0) :v 1.0))
L S S S  (fit-anim xs :tolerance 0.1)
```

Laufen sie in jedem Tick, gibt `check` den Hinweis an ihnen wie an der Liste ([[INCR-28]]):

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@3,W-KOSTEN-02@4
(defrecord Wert (t Duration) (v Float))
(let [xs (list (Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v (seconds now)))
      a (fit-anim xs :tolerance 0.1)
      b (anim xs)]
  1)
```

## Modell

```python
OVER_COLLECTION = [*OPERATIONS,                          # what runs over a collection or builds one: chapter 64, 85,
    'take', 'take-last', 'drop-last', 'find', 'find-last', 'remove-where', 'update-where', 'flatten',     # chapter 73,
    'merge', 'retain', 'curve', 'fit-curve', 'mesh', 'draw', 'draw-strokes', 'anim', 'fit-anim']      # EACH-33, chapters 63, 77 and 81
ONCE = []                 # what calls a function that stands in it, at most once where it stands (chapter 95)
LOOPS = ['for-each', 'generate', *OVER_COLLECTION]       # small only where their work on the GPU is fixed (INCR-15); chapter 82 adds what runs over a text
```
