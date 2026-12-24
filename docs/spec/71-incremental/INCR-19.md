---
type: rule
id: INCR-19
title: "Was steht, gehört zum Kontext"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 16"
---
# INCR-19 Was steht, gehört zum Kontext

> Was steht, gehört zum Ausdruck in dem Kontext, in dem er gerechnet wird, und lebt so lange wie dieser Kontext, wie eine Zelle: je Aufruf eines Operators, je Zweig, je Element eines `for-each`.

Der erste Satz von kern 7 Nr. 16, wörtlich ([[ADR-0085]]). Die Elemente eines `for-each` zählen nach Schlüssel oder Index (`nf-abschluss.md` Punkt 5, Z2), wie ihre Zellen ([[EACH-12]]); je Aufruf eines Operators zeigt [[INCR-18]]. Im Element 0 ist `k` in jedem Tick 1; dass die Liste in Tick 3 eine andere ist, ändert dort nichts:

```fuga clean value=[0|1],[0|1],[0|10],[0|10]
(let [n  (+ (prev n 0) 1)
      xs (if (< n 3) [1 2] [1 5])]
  (for-each [k xs] (fold 0 (range k) (fn [a y] (+ a y)))))
```

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       xs (if (< n 3) [1 2] [1 5])]
...   (for-each [k xs] (fold 0 (range k) (fn [a y] (+ a y)))))''')
L S - -  [1 2]
- - L S  [1 5]
L S L S  (for-each [k xs] (fold 0 (range k) (fn [a y] (+ a y))))
L S S S  (fold 0 (range k) (fn [a y] (+ a y)))  (im Element 0)
L S L S  (fold 0 (range k) (fn [a y] (+ a y)))  (im Element 1)
L S S S  (range k)  (im Element 0)
L S L S  (range k)  (im Element 1)
```

Mit `:key k` gehört, was steht, zum Schlüssel. Der Schlüssel 2 kommt ab Tick 3 nicht mehr vor, und mit ihm endet, was in seinem Element stand; der Schlüssel 5 kommt in Tick 3 zum ersten Mal vor (P5):

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       xs (if (< n 3) [1 2] [1 5])]
...   (for-each [k xs :key k] (fold 0 (range k) (fn [a y] (+ a y)))))''')
L S - -  [1 2]
- - L S  [1 5]
L S L S  (for-each [k xs :key k] (fold 0 (range k) (fn [a y] (+ a y))))
L S S S  (fold 0 (range k) (fn [a y] (+ a y)))  (beim Schlüssel 1)
L S - -  (fold 0 (range k) (fn [a y] (+ a y)))  (beim Schlüssel 2)
- - L S  (fold 0 (range k) (fn [a y] (+ a y)))  (beim Schlüssel 5)
L S S S  (range k)  (beim Schlüssel 1)
L S - -  (range k)  (beim Schlüssel 2)
- - L S  (range k)  (beim Schlüssel 5)
```

Ebenso in einer Kette aus `|>`: Der `for-each`, den die Kette ausschreibt ([[DEFOP-31]]), hat seine Elemente wie jeder andere, und der Bericht zeigt ihn so, wie die Kette ihn ausschreibt, und an der Stelle, die er dann hat ([[REWRITE-02]]):

```pycon
>>> report('(|> [1 2] (for-each [k :key k] (count (range k))))')
L S S S  (for-each [k [1 2] :key k] (count (range k)))
L S S S  [1 2]
L S S S  (count (range k))  (beim Schlüssel 1)
L S S S  (count (range k))  (beim Schlüssel 2)
L S S S  (range k)  (beim Schlüssel 1)
L S S S  (range k)  (beim Schlüssel 2)
```

Kommt ein Schlüssel wieder, nachdem sein Element endete, läuft, was darin steht, wie beim ersten Mal:

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       xs (if (= n 2) [1] [1 2])]
...   (for-each [k xs :key k] (fold 0 (range k) (fn [a y] (+ a y)))))''')
- L - -  [1]
L - S S  [1 2]
L L L S  (for-each [k xs :key k] (fold 0 (range k) (fn [a y] (+ a y))))
L S S S  (fold 0 (range k) (fn [a y] (+ a y)))  (beim Schlüssel 1)
L - L S  (fold 0 (range k) (fn [a y] (+ a y)))  (beim Schlüssel 2)
L S S S  (range k)  (beim Schlüssel 1)
L - L S  (range k)  (beim Schlüssel 2)
```

Ruft ein Operator einen anderen, gehört, was in diesem steht, zu beiden Aufrufen, von außen nach innen:

```pycon
>>> report('''(defop innen [(k Int)] -> Int (fold 0 (range k) (fn [a i] (+ a i))))
... (defop aussen [(k Int)] -> Int (+ (innen k) (count [k])))
... (aussen 3)''')
L S S S  (fold 0 (range k) (fn [a i] (+ a i)))  (im Aufruf (aussen 3), im Aufruf (innen k))
L S S S  (range k)  (im Aufruf (aussen 3), im Aufruf (innen k))
L S S S  (innen k)  (im Aufruf (aussen 3))
L S S S  (count [k])  (im Aufruf (aussen 3))
L S S S  [k]  (im Aufruf (aussen 3))
L S S S  (aussen 3)
```

Eine Bindung, die wartet, rechnet dort, wo ihr `let` steht ([[LET-05]]), auch wenn sie zuerst im Aufruf einer Funktion gebraucht wird; ihr `for-each` gehört zu keinem der Aufrufe, und dass in Tick 3 ein anderer ihn braucht, ändert nichts:

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       xs (for-each [i [1 2]] (* i 2))
...       f  (fn [] (count xs))
...       g  (fn [] (count xs))]
...   (if (< n 3) (f) (g)))''')
L S S S  (for-each [i [1 2]] (* i 2))
L S S S  [1 2]
L S - -  (count xs)  (im Aufruf (f))
- - L S  (count xs)  (im Aufruf (g))
```

Mischt die Bibliothek mit einer Instanz von `Lerp` ([[IFACE-28]]), ruft sie deren Methode für jeden Teil auf, dessen Typ die Instanz nennt, und jeder dieser Aufrufe ist ein Kontext für sich. Haben zwei Teile denselben Typ, steht im Bericht für jeden eine Zeile, die des zweiten mit `zum 2. Mal`. Hier ändert sich nur der zweite Teil des Paares, und der erste bleibt stehen:

```pycon
>>> S = """(defrecord S (n Float))
... (instance Lerp S (lerp [a b w] (S :n (sum [a.n b.n]))))
... """
>>> paar = """(let [k (+ (prev k 0.0) 1.0)
...       a (pair (S :n 1.0) (S :n k))
...       m (mix a a 0.5)]
...   (+ m.first.n m.second.n))"""
>>> report(S + paar)
L S S S  (sum [a.n b.n])  (im Aufruf (mix a a 0.5))
L L L L  (sum [a.n b.n])  (zum 2. Mal, im Aufruf (mix a a 0.5))
L S S S  [a.n b.n]  (im Aufruf (mix a a 0.5))
L L L L  [a.n b.n]  (zum 2. Mal, im Aufruf (mix a a 0.5))
L L L L  (mix a a 0.5)
>>> both_runs(S + paar)
([(4.0, []), (6.0, []), (8.0, []), (10.0, [])], [(4.0, []), (6.0, []), (8.0, []), (10.0, [])])
```

Ebenso bei einem Record mit zwei Feldern desselben Typs, auch wo sich nur das Gewicht ändert, das diese Instanz nicht liest:

```pycon
>>> S = """(defrecord S (n Float))
... (instance Lerp S (lerp [a b w] (S :n (sum [a.n b.n]))))
... """
>>> record = """(defrecord P (x S) (y S))
... (derive Lerp P)
... (let [k (+ (prev k 0.0) 0.25)
...       a (P :x (S :n 1.0) :y (S :n 3.0))
...       m (mix a a k)]
...   (+ m.x.n m.y.n))"""
>>> report(S + record)
L S S S  (sum [a.n b.n])  (im Aufruf (mix a a k))
L S S S  (sum [a.n b.n])  (zum 2. Mal, im Aufruf (mix a a k))
L S S S  [a.n b.n]  (im Aufruf (mix a a k))
L S S S  [a.n b.n]  (zum 2. Mal, im Aufruf (mix a a k))
L L L L  (mix a a k)
>>> both_runs(S + record)
([(8.0, []), (8.0, []), (8.0, []), (8.0, [])], [(8.0, []), (8.0, []), (8.0, []), (8.0, [])])
```

## Modell

Endet ein Element ([[EACH-16]]), endet mit ihm, was in ihm stand, auch in einem Aufruf darin: Wird es wieder gebraucht, läuft es.

```python
def ended_with(report, anew):
    """What stood in an element that ended in the tick before ends with it."""
    for place, key in report.now.items():
        if key in report.seen and any(ended(gone) and lies_in(p, gone) for gone in anew for p in place[0] + (place[1],)):
            report.seen[key].anchor = None
```
