---
type: rule
id: SWAP-26
title: "Strukturelle Parameter"
status: proposed
source: "kern 3 Nr. 9"
---
# SWAP-26 Strukturelle Parameter

> Ein Parameter ist strukturell, wenn ein Literal an ihm eine Strukturstelle ist (W8 Regel 4): wenn sein Wert im Körper oder in einem aufgerufenen Operator Menge, Zuordnung oder Gestalt von Zellen und Ressourcen bestimmt oder neuen Code verlangt.

Aus kern 3 Nr. 9, Satz 1. Eine Strukturstelle ist nach dem späteren N23 eine Angabe oder ein Parameter, der strukturell ist ([[SWAP-27]]). In `teile` gibt `n` dem Pool seine Kapazität. Die Literale 2 und 5 sind also Struktur, und nach dem Swap findet jeder Aufruf seinen unveränderten wieder ([[SWAP-05]]) und damit den Pool mit seiner Kapazität:

```fuga clean value=0,0,-1,2,3
(defrecord Teil (x Int))
(defop teile [(n Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (count ps)))
(- (teile 2) (teile 5))
;; === swap 3
(defrecord Teil (x Int))
(defop teile [(n Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (count ps)))
(- (teile 5) (teile 2))
```

Ebenso durch einen zweiten Operator:

```fuga clean value=0,0,-1,2,3
(defrecord Teil (x Int))
(defop teile [(n Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (count ps)))
(defop aussen [(m Int)] -> Int (teile m))
(- (aussen 2) (aussen 5))
;; === swap 3
(defrecord Teil (x Int))
(defop teile [(n Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (count ps)))
(defop aussen [(m Int)] -> Int (teile m))
(- (aussen 5) (aussen 2))
```

Und wenn das Argument gerechnet ist:

```fuga clean value=0,0,-1,2,3
(defrecord Teil (x Int))
(defop teile [(n Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (count ps)))
(- (teile (+ 1 1)) (teile (+ 4 1)))
;; === swap 3
(defrecord Teil (x Int))
(defop teile [(n Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (count ps)))
(- (teile (+ 4 1)) (teile (+ 1 1)))
```

Ein Parameter mit Namen gibt seinen Wert hinter dem Schlüsselwort; `d` ist kein struktureller, und der Swap darf sein Literal ändern:

```fuga clean value=0,0,-1,38,48
(defrecord Teil (x Int))
(defop teile [(d Int) :n (n Int :default 2)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (* d (count ps))))
(- (teile 1 :n 2) (teile 1 :n 5))
;; === swap 3
(defrecord Teil (x Int))
(defop teile [(d Int) :n (n Int :default 2)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (* d (count ps))))
(- (teile 10 :n 5) (teile 1 :n 2))
```

Steht der Operator selbst als Funktion da ([[FN-16]]), verfolgt das Modell seine Parameter nicht, und es ordnet nur zu, wo es darauf nicht ankommt (Kasten `structure` in [[69-swap]]):

```fuga clean open=structure ticks=4
(defop viele [(n Int)] -> Int (count (range n)))
(let [f viele]
  (- (+ (f 0) (let [n (+ (prev n 0) (viele 1))] n))
     (let [n (+ (prev n 0) (viele 10))] n)))
;; === swap 3
(defop viele [(n Int)] -> Int (count (range n)))
(let [f viele]
  (- (+ (f 0) (let [n (+ (prev n 0) (viele 10))] n))
     (let [n (+ (prev n 0) (viele 1))] n)))
```

## Modell

```python
def arguments_of(b, side):
    """What each call gives a parameter of a defop; None for any other binding, such as the name of the defop (which has no
    index), and where the operator stands as a function."""
    form, facts = side.nodes[b.place], side.facts
    if head_of(form) != 'defop' or b.index is None or any(d.path == b.place for u, d in bare_operator_names(facts)):
        return None
    first, named = param_parts(defop_parts(form)[1])
    calls = [side.nodes[c.path].items[1:] for c, d in operator_calls(facts) if d.path == b.place]
    if b.index < len(first):
        return [items[b.index] for items in calls]
    return [v for items in calls for w, v in zip(items[len(first)::2], items[len(first) + 1::2]) if w.text == ':' + b.name]
```
