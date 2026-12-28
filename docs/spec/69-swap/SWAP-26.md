---
type: rule
id: SWAP-26
title: "Strukturelle Parameter"
status: proposed
source: "kern 3 Nr. 9"
---
# SWAP-26 Strukturelle Parameter

> Ein Parameter ist strukturell, wenn ein Literal an ihm eine Strukturstelle ist (W8 Regel 4): wenn sein Wert im Körper oder in einem aufgerufenen Operator Menge, Zuordnung oder Gestalt von Zellen und Ressourcen bestimmt oder neuen Code verlangt.

Aus kern 3 Nr. 9, Satz 1. „Strukturstelle“ heißt hier, was N23 in `nd-abschluss.md` „strukturell“ nennt; „Stelle“ steht dort nur noch für den Ort einer Zelle ([[SWAP-27]], [[SWAP-08]]). In `teile` gibt `n` dem Pool seine Kapazität. Die Literale 2 und 5 sind also Struktur, und nach dem Swap findet jeder Aufruf seinen unveränderten wieder; das Beispiel steht in [[SWAP-05]].

Der Weg führt auch durch einen zweiten Operator:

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

Ein Parameter mit Namen gibt seinen Wert hinter dem Schlüsselwort. `d` und `:e` sind keine strukturellen, und der Swap darf ihre Literale ändern:

```fuga clean value=0,0,-1,38,48
(defrecord Teil (x Int))
(defop teile [(d Int) :e (e Int :default 0) :n (n Int :default 2)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (+ e (* d (count ps)))))
(- (teile 1 :e 0 :n 2) (teile 1 :e 0 :n 5))
;; === swap 3
(defrecord Teil (x Int))
(defop teile [(d Int) :e (e Int :default 0) :n (n Int :default 2)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (+ e (* d (count ps)))))
(- (teile 10 :e 100 :n 5) (teile 1 :e 100 :n 2))
```

„Funktionsparameter sind es immer“, sagt der zweite Satz. Ein `fn` ist kein Literal; der Vergleich lässt es nicht weg, und zwei Aufrufe mit verschiedenen `fn` unterscheidet er. Eine Zahl in einem `fn` bleibt ein Wert: „Das erste ist ein Wert: kein Übersetzen (W8). Das zweite ist Struktur“ (`nf-abschluss.md`, Schritt 3, zu einem Swap, der eine Zahl in einem `fn` ändert, und einem zweiten, der den `fn` ersetzt). Hier unterscheidet die beiden `fn` nur eine Zahl, und es gilt die Reihenfolge:

```fuga clean value=-9,-18,-27,-18,-9,0
(defop an [(f (Fn [Int] Int))] -> Int (let [n (f (prev n 0))] n))
(- (an (fn [x] (+ x 1))) (an (fn [x] (+ x 10))))
;; === swap 3
(defop an [(f (Fn [Int] Int))] -> Int (let [n (f (prev n 0))] n))
(- (an (fn [x] (+ x 10))) (an (fn [x] (+ x 1))))
```

Hier unterscheidet sie mehr, und jeder Aufruf findet seinen, obwohl der Swap auch eine Zahl ändert:

```fuga clean value=-9,-18,-27,37,47,57
(defop an [(f (Fn [Int] Int))] -> Int (let [n (f (prev n 0))] n))
(- (an (fn [x] (+ x 1))) (an (fn [x] (+ 10 x))))
;; === swap 3
(defop an [(f (Fn [Int] Int))] -> Int (let [n (f (prev n 0))] n))
(- (an (fn [x] (+ 10 x))) (an (fn [x] (+ x 0))))
```

Auch über einen benannten Parameter, dessen Name außerhalb des Operators etwas anderes meint ([[DEFOP-08]]), mit einem Argument oder mit seinem `:default`, hier in einem Programm aus zwei Modulen:

```fuga clean value=0,0,-1,2,3
(module haupt)
(use fx)
(defrecord Teil (x Int))
(defop max [(a Int)] -> Int 2)
(defop teile [:max (max Int :default 2)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity max :domain :cpu)) [(Teil :x 1)])] (count ps)))
(- (teile) (teile :max 5))
;; ---
(module fx)
(defop glow [(a Float)] -> Float a)
;; === swap 3
(module haupt)
(use fx)
(defrecord Teil (x Int))
(defop max [(a Int)] -> Int 2)
(defop teile [:max (max Int :default 2)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity max :domain :cpu)) [(Teil :x 1)])] (count ps)))
(- (teile :max 5) (teile))
;; ---
(module fx)
(defop glow [(a Float)] -> Float a)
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
def arguments_of(b, side, at=None):
    """What each call gives a parameter of a defop, or the call at this place: the argument, else the default; None for any
    other binding, such as the name of the defop (which has no index), and where the operator stands as a function."""
    form, facts = side.nodes[b.place], side.facts
    if head_of(form) != 'defop' or b.index is None or any(d.path == b.place for u, d in bare_operator_names(facts)):
        return None
    first, named = param_parts(defop_parts(form)[1])
    calls = [side.nodes[c.path].items[1:] for c, d in operator_calls(facts) if d.path == b.place and at in (None, c.path)]
    if b.index < len(first):
        return [items[b.index] for items in calls]
    default = next(p.items[3:] for w, p in named if w.text == ':' + written_name(b.name))
    return [v for items in calls
            for v in [v for w, v in zip(items[len(first)::2], items[len(first) + 1::2]) if w.text == ':' + written_name(b.name)] or default]
```
