---
type: rule
id: INCR-40
title: "Was der Swap wiederfindet, steht weiter"
status: decided
decisions:
  - "[[ADR-0108]]"
---
# INCR-40 Was der Swap wiederfindet, steht weiter

> Was von einem Ausdruck steht, ordnet der Swap zu wie den Zustand einer Form.

Aus P6 ([[ADR-0108]]), die Zuordnung des Ausdrucks, nach der [[NR-60]] in [[INCR-09]] fragte. Was stehen bleibt, sagt [[INCR-06]], und dass es zu seinem Kontext gehört, [[INCR-19]]; welchen Zustand einer Form der Swap zuordnet, sagen [[SWAP-08]], [[SWAP-18]], [[SWAP-19]] und [[SWAP-20]], für einen Aufruf und ein `for-each` [[SWAP-04]] bis [[SWAP-07]]. Einen Wert ändert das nie ([[ZS-30]]): Was der Swap wiederfindet, steht nur, wenn seine Eingänge gleich sind ([[INCR-09]], [[SWAP-15]]).

Der Swap schiebt eine 0 vor `n`. `(count [1 2])` ist an seiner neuen Stelle der einzige `count` und steht:

```fuga clean value=3,4,5,6
(let [n (+ (prev n 0) 1)] (+ n (count [1 2])))
;; === swap 2
(let [n (+ (prev n 0) 1)] (+ 0 n (count [1 2])))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)] (+ n (count [1 2])))
... ;; === swap 2
... (let [n (+ (prev n 0) 1)] (+ 0 n (count [1 2])))''')
L S S S  (count [1 2])
L S S S  [1 2]
```

Ebenso, wenn der Swap ein `let` darum legt oder im Körper eines `for-each` davor etwas einfügt. Der `for-each` selbst läuft, denn sein Text ändert sich; was in den Elementen steht, steht weiter:

```pycon
>>> report('''(let [k 3] (count (range k)))
... ;; === swap 2
... (let [k 3] (let [j 1] (+ j (count (range k)))))''')
L S S S  (count (range k))
L S S S  (range k)
```

```pycon
>>> report('''(for-each [x [1 2]] (count (range x)))
... ;; === swap 2
... (for-each [x [1 2]] (+ 0 (count (range x))))''')
L S L S  (for-each [x [1 2]] (+ 0 (count (range x))))
L S S S  [1 2]
L S S S  (count (range x))  (im Element 0)
L S S S  (count (range x))  (im Element 1)
L S S S  (range x)  (im Element 0)
L S S S  (range x)  (im Element 1)
```

Von zwei gleichen Ausdrücken findet jeder seinen nach der Reihenfolge ([[SWAP-19]]), denn der dritte, den der Swap davorstellt, sieht ohne seine Zahlen genauso aus. Der erste läuft mit den neuen Zahlen, der zweite steht, und der dritte läuft zum ersten Mal, obwohl sein Text schon da war:

```fuga clean value=5,5,6,6
(+ 1 (count [1 2]) (count [1 2]))
;; === swap 2
(+ (count [3 4]) (count [1 2]) (count [1 2]))
```

```pycon
>>> report('''(+ 1 (count [1 2]) (count [1 2]))
... ;; === swap 2
... (+ (count [3 4]) (count [1 2]) (count [1 2]))''')
L S L S  (count [3 4])
L S L S  [3 4]
L S S S  (count [1 2])
L S S S  [1 2]
- - L S  (count [1 2])
- - L S  [1 2]
```

Der ganze Wert einer Bindung folgt ihrem Namen, auch wenn die Bindung im `let` rückt ([[SWAP-18]]):

```pycon
>>> report('''(let [s (count [1 2])] s)
... ;; === swap 2
... (let [j (count [3]) s (count [1 2])] (+ j s))''')
- - L S  (count [3])
- - L S  [3]
L S S S  (count [1 2])
L S S S  [1 2]
```

Steht er danach nur in einem Teil des Werts, ist er nicht mehr der ganze, und der Swap findet ihn nicht. Er läuft zum ersten Mal, denn bei ihm steht noch nichts ([[INCR-19]]):

```pycon
>>> report('''(let [s (count [1 2])] s)
... ;; === swap 2
... (let [s (+ 0 (count [1 2]))] s)''')
L S - -  (count [1 2])
- - L S  (count [1 2])
L S S S  [1 2]
```

Auch ob ein Eingang hin und zurück ging ([[INCR-08]]), sieht der Bericht über den Swap hinweg, denn der Swap findet die Zelle von `k`. In Tick 2 braucht niemand den `count`, und `k` ist 2 statt 1; danach darf er laufen und muss nicht:

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       k (if (= n 2) 2 1)]
...   (if (= n 2) k (count (range k))))
... ;; === swap 2
... (let [j 0]
...   (let [n (+ (prev n 0) 1)
...         k (if (= n 2) 2 1)]
...     (if (= n 2) j (count (range k)))))''')
L - D D  (count (range k))
L - D D  (range k)
```

Steht an der Stelle eine Form einer anderen Art, ist sie ein anderer Ausdruck und läuft zum ersten Mal; was in ihr steht, findet der Swap:

```pycon
>>> report('''(count [1 2])
... ;; === swap 2
... (fold 0 [1 2] (fn [a x] (+ a x)))''')
L S - -  (count [1 2])
- - L S  (fold 0 [1 2] (fn [a x] (+ a x)))
L S S S  [1 2]
```

Ebenso an einer Bindung: Ein Aufruf eines Operators ohne Zustand ist nicht dieselbe Instanz wie das `for-each`, das dort stand, denn [[SWAP-06]] ordnet Instanzen mit Zustand ([[SWAP-04]]). Die Elemente des `for-each` sind ein Verlust, darum trägt der Swap `confirm`:

```pycon
>>> report('''(defop paar [(a Int)] -> (List Int) [a a])
... (let [s (for-each [x [1 2]] x)] s)
... ;; === swap 2 confirm
... (defop paar [(a Int)] -> (List Int) [a a])
... (let [s (paar 1)] s)''')
- - L S  [a a]  (im Aufruf (paar 1))
L S - -  (for-each [x [1 2]] x)
- - L S  (paar 1)
L S - -  [1 2]
```

Was in einem Aufruf steht, geht mit dem Aufruf. Die beiden Aufrufe von `f` sehen ohne ihre Zahlen gleich aus, und jeder findet seinen über die Reihenfolge:

```pycon
>>> report('''(let [f (fn [k] (count (range k)))]
...   (+ (f 3) (f 4)))
... ;; === swap 2
... (let [f (fn [k] (count (range k)))]
...   (+ 0 (f 3) (f 4)))''')
L S S S  (count (range k))  (im Aufruf (f 3))
L S S S  (count (range k))  (im Aufruf (f 4))
L S S S  (range k)  (im Aufruf (f 3))
L S S S  (range k)  (im Aufruf (f 4))
```

Ruft die neue Fassung einen Operator nicht mehr auf, endet mit dem Aufruf, was in ihm stand:

```pycon
>>> report('''(defop summe [(k Int)] -> Int (count (range k)))
... (+ (summe 3) (count [1 2]))
... ;; === swap 2
... (defop summe [(k Int)] -> Int (count (range k)))
... (+ 3 (count [1 2]))''')
L S - -  (count (range k))  (im Aufruf (summe 3))
L S - -  (range k)  (im Aufruf (summe 3))
L S - -  (summe 3)
L S S S  (count [1 2])
L S S S  [1 2]
```

Eine Zelle, die der Swap nicht findet, gibt es danach nicht mehr, auch nicht für einen weiteren Swap. Hier geht mit dem ersten `n` verloren, und der `count` steht über beide hinweg:

```pycon
>>> report('''(let [n (+ (prev n 0) 1)] (+ n (count [1 2])))
... ;; === swap 2 confirm
... (let [k 1] (+ k (count [1 2])))
... ;; === swap 3
... (let [k 2] (+ k (count [1 2])))''')
L S S S  (count [1 2])
L S S S  [1 2]
```

Bekommt ein Pool durch den Swap mehr Plätze ([[SWAP-28]]), ist das für den, der ihn liest, ein anderer Wert. Hier ist der eine Platz ab Tick 1 voll, und in Tick 3 kommt der zweite dazu:

```pycon
>>> report('''(let [ps (append (prev ps (pool Int :capacity 1 :domain :cpu)) [1])] (count ps))
... ;; === swap 2
... (let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])] (count ps))''')
L L L L  (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])
L - - -  (pool Int :capacity 1 :domain :cpu)
L S S S  [1]
L S L S  (count ps)
```

Ändert der Swap den Körper einer Methode, steht darin weiter, was der Swap wiederfindet, wie im Körper eines `defop`, auch wo der Aufruf danach an einer anderen Stelle steht:

```pycon
>>> report('''(defop plus [(a Int)] -> Int (+ a (count (range 3))))
... (plus 1)
... ;; === swap 2
... (defop plus [(a Int)] -> Int (+ 1 (+ a (count (range 3)))))
... (+ 1 (plus 1))''')
L S S S  (count (range 3))  (im Aufruf (plus 1))
L S S S  (range 3)  (im Aufruf (plus 1))
L S L S  (plus 1)
>>> report('''(definterface M [t] (plus [(a t)] -> t))
... (instance M Int (plus [a] (+ a (count (range 3)))))
... (plus 1)
... ;; === swap 2
... (definterface M [t] (plus [(a t)] -> t))
... (instance M Int (plus [a] (+ 1 (+ a (count (range 3))))))
... (+ 1 (plus 1))''')
L S S S  (count (range 3))  (im Aufruf (plus 1))
L S S S  (range 3)  (im Aufruf (plus 1))
L S L S  (plus 1)
```

Ebenso in einer Instanz, mit der die Bibliothek mischt, bei jedem ihrer Aufrufe ([[INCR-19]]). Gibt es die Instanz in der neuen Fassung nicht mehr, endet, was in ihr stand:

```pycon
>>> kopf = '(defrecord S (n Float))\n'
>>> summe = '(instance Lerp S (lerp [a b w] (S :n (sum [a.n b.n]))))\n'
>>> mehr = '(instance Lerp S (lerp [a b w] (S :n (+ 1.0 (sum [a.n b.n])))))\n'
>>> mischen = '(let [a (pair (S :n 1.0) (S :n 3.0)) m (mix a a 0.5)] m.second.n)'
>>> report(kopf + summe + mischen + '\n;; === swap 2\n' + kopf + mehr + mischen)
L S S S  (sum [a.n b.n])  (im Aufruf (mix a a 0.5))
L S S S  (sum [a.n b.n])  (im Aufruf (mix a a 0.5) zum 2. Mal)
L S S S  [a.n b.n]  (im Aufruf (mix a a 0.5))
L S S S  [a.n b.n]  (im Aufruf (mix a a 0.5) zum 2. Mal)
L S L S  (mix a a 0.5)
>>> both_runs(kopf + summe + mischen + '\n;; === swap 2\n' + kopf + mehr + mischen)
([(6.0, []), (6.0, []), (7.0, []), (7.0, [])], [(6.0, []), (6.0, []), (7.0, []), (7.0, [])])
>>> report(kopf + summe + mischen + '\n;; === swap 2\n' + kopf + '(derive Lerp S)\n' + mischen)
L S - -  (sum [a.n b.n])  (im Aufruf (mix a a 0.5))
L S - -  (sum [a.n b.n])  (im Aufruf (mix a a 0.5) zum 2. Mal)
L S - -  [a.n b.n]  (im Aufruf (mix a a 0.5))
L S - -  [a.n b.n]  (im Aufruf (mix a a 0.5) zum 2. Mal)
L S - -  (mix a a 0.5)
```

## Modell

```python
def swapped(report, trees):
    """What stands after a swap: each expression, and what the cells held in each tick, by their places in the new version."""
    a, b = side_of(report.trees), side_of(trees)
    top = Pair(a, b, body_of(a.trees, 'main'), body_of(b.trees, 'main'))
    now, given = {}, {}
    for (contexts, place), key in report.now.items():
        there = tuple(expression_in_b(p, top) for p in contexts + (place,))
        if None not in there:
            now.setdefault((there[:-1], there[-1]), key)
    for u, cells in report.given.items():
        given[u] = {there: v for c, v in cells.items() for there in [follows(c, top)] if there}
    return now, given


def expression_in_b(place, top):
    """The place in B of an expression of A that is not small, or of a call around it: an instance as the swap finds it
    (SWAP-04), another form as its state; None where the swap finds none."""
    if isinstance(place[-1], tuple):
        there = expression_in_b(place[:-1], top)
        return there and there + place[-1:]                   # the how manieth call of an instance in a mix (INCR-19)
    f = frame(place, top)
    if f is None or f[2] not in f[0].old.at:
        return None
    p, before, last = f
    if any(s.node.path == last for s, op in operators(p.old)):
        there = instances(p).get(last)
    else:
        s = partner(p.old.at[last], None, p)
        there = s and s.node
    return before + there.path if there else None
```
