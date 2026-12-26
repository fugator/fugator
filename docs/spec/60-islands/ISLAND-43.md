---
type: rule
id: ISLAND-43
title: "`:nan-guard false`"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# ISLAND-43 `:nan-guard false`

> In einer Island mit `:nan-guard false` hat keine Zelle diesen Schutz: Sie nimmt jeden Wert an, wie er ist, auch als Startwert.

Satz N43 zu P8 ([[ADR-0162]]), aus `ne-abschluss.md` 6.5 Punkt 5; „diesen Schutz“ ist der aus [[98-finite]]. `x` ist im ersten Tick Unendlich, danach Unendlich minus Unendlich, also NaN; `(= x x)` ist dann falsch ([[NUM-22]]):

```fuga clean value=0.0,1.0,2.0,2.0
(defisland a :tick 60 :nan-guard false :out [(n Float :init 0.0)]
  (let [x (- (/ 1.0 0.0) (prev x 0.0))] (send (if (= x x) 1.0 2.0) -> n)))
(port a n)
```

Mit dem Schutz ist `x` in jedem Tick Unendlich, denn `prev` liest immer seinen Startwert ([[FINITE-12]]):

```fuga clean value=0.0,1.0,1.0,1.0
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [x (- (/ 1.0 0.0) (prev x 0.0))] (send (if (= x x) 1.0 2.0) -> n)))
(port a n)
```

So lässt sich „noch kein Treffer“ mit Unendlich sagen; `d` ist 3, 2, 1:

```fuga clean value=9.0,3.0,2.0,1.0
(defisland a :tick 60 :nan-guard false :out [(n Float :init 9.0)]
  (let [t (+ (prev t 0) 1)
        d (- 4.0 (float t))
        best (min (prev best (/ 1.0 0.0)) d)]
    (send best -> n)))
(port a n)
```

Auch ein Teil steht so in der Zelle, wie er kam; in Tick 2 der Island ist das zweite Element NaN, und in Tick 3 liest es `prev`:

```fuga clean value=[0.0],[1.0|1.0],[1.0|1.0],[1.0|0.0],[1.0|1.0]
(defisland a :tick 60 :nan-guard false :out [(ns (List Float) :init [0.0])]
  (let [t (+ (prev t 0) 1)
        xs [1.0 (if (= t 2) (/ 0.0 0.0) 5.0)]
        d (prev xs [2.0 3.0])]
    (send (for-each [x d] (if (= x x) 1.0 0.0)) -> ns)))
(port a ns)
```

Ebenso, was ein Operator mit Zustand behält ([[STATE-43]]): `smooth` rechnet mit dem NaN weiter und kommt nicht mehr davon los.

```fuga clean value=9.0,1.0,0.0,0.0,0.0
(defisland a :tick 60 :nan-guard false :out [(n Float :init 9.0)]
  (let [t (+ (prev t 0) 1)
        y (smooth (if (= t 2) (/ 0.0 0.0) 2.0) 0.5)]
    (send (if (= y y) 1.0 0.0) -> n)))
(port a n)
```

## Modell

```python
def takes_everything(head):
    """Does the head of this island say :nan-guard false?"""
    value = head.get(':nan-guard')
    return value is not None and text_of(value) == 'false'
```
